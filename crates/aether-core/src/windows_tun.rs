use crate::tun_client::{DaemonResponse, REQUIRED_DAEMON_VERSION};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use std::os::windows::{ffi::OsStrExt, io::{AsRawHandle, FromRawHandle, OwnedHandle}, process::CommandExt};
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Mutex;
use windows_sys::Win32::{System::JobObjects::*, UI::Shell::ShellExecuteW};

struct Session {
    generation: u64,
    starting: bool,
    channel: Option<tokio::net::TcpStream>,
}

static SESSION: Mutex<Session> = Mutex::const_new(Session {
    generation: 0, starting: false, channel: None,
});

fn elevate(port: u16, control: u16, nonce: uuid::Uuid) -> Result<()> {
    let exe = std::env::current_exe()?;
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let args: Vec<u16> = format!("--windows-tun {port} {control} {nonce}").encode_utf16().chain([0]).collect();
    // Only the fixed helper branch runs with UAC approval. No shell is involved.
    let result = unsafe {
        ShellExecuteW(std::ptr::null_mut(), windows_sys::w!("runas"), path.as_ptr(),
            args.as_ptr(), std::ptr::null(), 1)
    };
    ensure!(result as isize > 32, "Windows VPN permission declined or unavailable");
    Ok(())
}

async fn start(proxy: &str, generation: u64) -> Result<tokio::net::TcpStream> {
    let addr: SocketAddrV4 = proxy.strip_prefix("socks5://").context("Expected local SOCKS5")?.parse()?;
    ensure!(*addr.ip()==Ipv4Addr::LOCALHOST && addr.port()!=0,"Use 127.0.0.1 for Windows TUN");
    let listener=tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST,0)).await?;
    let control=listener.local_addr()?.port();
    let nonce=uuid::Uuid::new_v4();
    tokio::task::spawn_blocking(move || elevate(addr.port(),control,nonce)).await??;
    tokio::time::timeout(Duration::from_secs(20),async {
        let (mut stream,_)=listener.accept().await?;
        let mut token=[0;16];
        stream.read_exact(&mut token).await?;
        ensure!(&token==nonce.as_bytes(),"Unexpected VPN helper response");
        ensure!(SESSION.lock().await.generation==generation,"Connection cancelled");
        stream.write_u8(1).await?;
        ensure!(stream.read_u8().await.context("sing-box could not start. Extract the full ZIP and check for conflicting VPNs.")?==1,"Windows TUN startup failed");
        Ok(stream)
    }).await.context("Timed out waiting for Windows VPN helper")?
}

pub async fn request(payload: Value) -> Result<DaemonResponse> {
    let mut s=SESSION.lock().await;
    let mut error=None;
    match payload["cmd"].as_str().unwrap_or("") {
        "start" if !s.starting && s.channel.is_none() => {
            s.starting=true;
            s.generation+=1;
            let generation=s.generation;
            drop(s);
            let result=start(payload["proxy"].as_str().unwrap_or(""),generation).await;
            s=SESSION.lock().await;
            if generation!=s.generation { bail!("Connection cancelled"); }
            s.starting=false;
            match result {
                Ok(stream)=>s.channel=Some(stream),
                Err(e)=>error=Some(e.to_string()),
            }
        }
        "stop"|"cleanup"=>{
            s.generation+=1;
            s.starting=false;
            if let Some(mut stream)=s.channel.take() {
                let _=stream.shutdown().await;
                let _=tokio::time::timeout(Duration::from_secs(4),stream.read_u8()).await;
            }
        }
        _=>{
            if let Some(stream)=s.channel.as_ref() {
                match stream.try_read(&mut [0]) {
                    Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{},
                    _=>{s.channel=None; error=Some("Windows tunnel stopped".into());}
                }
            }
        }
    }
    let active=s.channel.is_some();
    let state=if error.is_some() {"error"} else if active {"active"} else if s.starting {"starting"} else {"stopped"};
    Ok(DaemonResponse{
        ok:error.is_none(),version:REQUIRED_DAEMON_VERSION.into(),engine:"sing-box".into(),
        state:state.into(),tun_name:active.then(||"WeePeeN".into()),tx_bytes:0,rx_bytes:0,message:error,
    })
}

// Closing the final job handle terminates sing-box even if the helper crashes.
fn kill_on_close_job() -> Result<OwnedHandle> {
    unsafe {
        let handle=CreateJobObjectW(std::ptr::null(),std::ptr::null());
        ensure!(!handle.is_null(),"Cannot create Windows job");
        let job=OwnedHandle::from_raw_handle(handle);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION=std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        ensure!(SetInformationJobObject(handle, JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32)!=0,"Cannot set job limits");
        Ok(job)
    }
}

pub fn run_helper() -> Result<()> {
    let mut args=std::env::args().skip(2);
    let port=args.next().context("port")?.parse::<u16>()?;
    let control=args.next().context("control")?.parse::<u16>()?;
    let nonce=uuid::Uuid::parse_str(&args.next().context("session")?)?;
    ensure!(port>0 && control>0 && args.next().is_none(),"Invalid session");
    let mut stream=TcpStream::connect((Ipv4Addr::LOCALHOST,control))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(nonce.as_bytes())?;
    let mut ack=[0];
    stream.read_exact(&mut ack)?;
    ensure!(ack==[1],"Session cancelled");
    let exe=std::env::current_exe()?.with_file_name("sing-box.exe");
    // Keep an open read-only sharing handle until the engine exits.
    use std::os::windows::fs::OpenOptionsExt;
    use sha2::{Digest,Sha256};
    let mut image=std::fs::OpenOptions::new().read(true).share_mode(1).open(&exe)?;
    let mut sha=Sha256::new();
    std::io::copy(&mut image,&mut sha)?;
    ensure!(format!("{:x}",sha.finalize())=="60b7336156e510111d69ebe58a82d3cef4f96450ee1c4aa65927bd2c4bf4f663","Bundled sing-box checksum mismatch");
    let job=kill_on_close_job()?;
    let mut child=Command::new(&exe).current_dir(exe.parent().context("engine folder")?)
        .args(["run","-c","stdin"]).creation_flags(0x08000000)
        .stdin(Stdio::piped()).stderr(Stdio::piped()).stdout(Stdio::null()).spawn()?;
    if unsafe { AssignProcessToJobObject(job.as_raw_handle(),child.as_raw_handle()) }==0 {
        let _=child.kill();
        bail!("Cannot supervise Windows tunnel");
    }
    let stderr=child.stderr.take().context("engine log")?;
    let (tx,rx)=std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if line.contains("sing-box started") { let _=tx.send(()); }
        }
    });
    child.stdin.take().context("engine input")?.write_all(crate::windows_config::build(port).to_string().as_bytes())?;
    rx.recv_timeout(Duration::from_secs(15))?;
    stream.write_all(&[1])?;
    stream.set_read_timeout(Some(Duration::from_secs(1)))?;
    let mut missed=0;
    while child.try_wait()?.is_none() {
        match stream.read(&mut ack) {
            Err(e) if matches!(e.kind(),std::io::ErrorKind::WouldBlock|std::io::ErrorKind::TimedOut)=>{},
            _=>break,
        }
        if TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST,port).into(),Duration::from_secs(1)).is_err(){
            missed+=1;
            if missed>=3 { break; }
        } else { missed=0; }
    }
    let _=child.kill();
    let _=child.wait();
    Ok(())
}
