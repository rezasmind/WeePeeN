use serde_json::{Value,json};

pub fn build(port: u16) -> Value {
    // The local SOCKS dialer must not inherit the physical interface chosen
    // for the engine. Aether applies the profile's destination rules itself.
    json!({
        "log":{"level":"info","timestamp":false},
        "dns":{
            "servers":[{"type":"https","tag":"remote","server":"1.1.1.1","detour":"proxy"}],
            "strategy":"ipv4_only","final":"remote"
        },
        "inbounds":[{
            "type":"tun","tag":"vpn","interface_name":"WeePeeN",
            "address":["198.18.0.1/30","fdfe:dcba:9876::1/126"],
            "mtu":1400,"stack":"mixed","auto_route":true,"strict_route":true,
            "route_exclude_address":["127.0.0.0/8","::1/128"]
        }],
        "outbounds":[
            {"type":"socks","tag":"proxy","version":"5","server":"127.0.0.1",
             "server_port":port,"inet4_bind_address":"127.0.0.1"},
            {"type":"direct","tag":"physical"}
        ],
        "route":{
            "auto_detect_interface":true,
            "rules":[
                {"process_name":["aether.exe","psiphon-tunnel-core.exe","lyrebird.exe"],"outbound":"physical"},
                {"port":53,"action":"hijack-dns"},
                {"network":"udp","port":443,"action":"reject"},
                {"action":"sniff","timeout":"300ms"}
            ],
            "final":"proxy"
        }
    })
}

#[test]
fn windows_config_uses_selected_port_and_captures_both_families() {
    let v=build(21911);
    assert_eq!(v["outbounds"][0]["server_port"],21911);
    assert_eq!(v["inbounds"][0]["address"].as_array().unwrap().len(),2);
    assert_eq!(v["route"]["final"],"proxy");
    assert_eq!(v["dns"]["servers"][0]["detour"],"proxy");
    if let Some(bin)=std::env::var_os("SING_BOX_CHECK") {
        use std::{io::Write,process::{Command,Stdio}};
        let mut child=Command::new(bin).args(["check","-c","stdin"]).stdin(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(v.to_string().as_bytes()).unwrap();
        assert!(child.wait().unwrap().success());
    }
}
