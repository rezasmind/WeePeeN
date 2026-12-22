package com.weepeen.app;

import android.app.*;
import android.content.Intent;
import android.net.VpnService;
import android.os.*;
import hev.htproxy.TProxyService;
import java.io.*;
import java.net.*;
import java.nio.file.Files;
import java.util.*;
import java.util.concurrent.Executors;
import java.util.concurrent.ExecutorService;

public final class Tunnel extends VpnService {
    private static final ExecutorService worker = Executors.newSingleThreadExecutor();
    static volatile boolean busy;
    static volatile long started;
    static volatile String message = "Disconnected";
    private volatile boolean cancelled;
    private static final String CHANNEL = "vpn";

    private Notification notice(String text) {
        PendingIntent open = PendingIntent.getActivity(this,0,new Intent(this,Home.class),PendingIntent.FLAG_IMMUTABLE);
        PendingIntent stop = PendingIntent.getService(this,1,new Intent(this,Tunnel.class).setAction("stop"),PendingIntent.FLAG_IMMUTABLE);
        return new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_lock_lock)
            .setContentTitle("WeePeeN").setContentText(text).setContentIntent(open)
            .addAction(new Notification.Action.Builder(null,"Disconnect",stop).build())
            .setOngoing(true).build();
    }

    @Override public int onStartCommand(Intent intent,int flags,int id) {
        if(intent==null || "stop".equals(intent.getAction())) { cancel(); return START_NOT_STICKY; }
        if(busy) return START_NOT_STICKY;
        int n=intent.getIntExtra("country",0);
        if(n<0 || n>=Home.CODES.length) { stopSelf(); return START_NOT_STICKY; }
        NotificationManager notifications=getSystemService(NotificationManager.class);
        notifications.createNotificationChannel(new NotificationChannel(CHANNEL,"VPN connection",NotificationManager.IMPORTANCE_LOW));
        startForeground(1,notice("Connecting"));
        busy=true;
        message="Connecting…";
        worker.execute(()->runTunnel(n,notifications));
        return START_NOT_STICKY;
    }

    private boolean socksReady(int port) {
        try(Socket s=new Socket()) {
            s.connect(new InetSocketAddress("127.0.0.1",port),500);
            s.setSoTimeout(1500);
            s.getOutputStream().write(new byte[]{5,1,0});
            return s.getInputStream().read()==5 && s.getInputStream().read()==0;
        } catch(IOException e) { return false; }
    }

    private void runTunnel(int index, NotificationManager notifications) {
        java.lang.Process engine=null;
        ParcelFileDescriptor tun=null;
        boolean forwarding=false;
        String error="Could not start Aether";
        try {
            int port;
            try(ServerSocket sock=new ServerSocket(0,1,InetAddress.getByName("127.0.0.1"))) {
                port=sock.getLocalPort();
            }
            String libs=getApplicationInfo().nativeLibraryDir;
            String code=Home.CODES[index];
            List<String> args=new ArrayList<>(Arrays.asList(libs+"/libaether.so","--h3","--turbo","-4",
                "--native-lib-dir",libs,"--masque-sni","www.chess.com","--bind","127.0.0.1:"+port));
            if(index==0) args.add("--masque");
            else {
                if(index<=4) Collections.addAll(args,"--gool","--nat64",code);
                else Collections.addAll(args,"--masque","--handshake-via",code);
                Collections.addAll(args,"--exit-loc",code);
            }
            ProcessBuilder pb=new ProcessBuilder(args).directory(getFilesDir()).redirectErrorStream(true);
            pb.environment().put("HOME",getFilesDir().getAbsolutePath());
            pb.environment().put("TMPDIR",getCacheDir().getAbsolutePath());
            engine=pb.start();
            engine.getOutputStream().close();
            InputStream output=engine.getInputStream();
            new Thread(()->{
                try(InputStream in=output) { byte[] buffer=new byte[4096]; while(in.read(buffer)!=-1) {} }
                catch(IOException ignored) {}
            },"engine-output").start();
            long deadline=SystemClock.elapsedRealtime()+120000;
            error="No route available. Try Smart fastest.";
            while(!cancelled && engine.isAlive() && !socksReady(port)) {
                if(SystemClock.elapsedRealtime()>deadline) return;
                Thread.sleep(350);
            }
            if(cancelled || !engine.isAlive()) return;
            error="VPN permission or tunnel unavailable";
            File config=new File(getFilesDir(),"tunnel.yml");
            String yaml="tunnel:\n  mtu: 1400\nsocks5:\n  port: "+port+"\n  address: 127.0.0.1\n  udp: udp\n"
                +"mapdns:\n  address: 198.18.0.2\n  port: 53\n  network: 100.64.0.0\n  netmask: 255.192.0.0\n  cache-size: 10000\n";
            Files.write(config.toPath(),yaml.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            // Exclude only the engine's UID so it can reach the physical network.
            // Android blocks the unconfigured IPv6 family for this IPv4 tunnel.
            tun=new Builder().setSession("WeePeeN").setMtu(1400)
                .addAddress("198.18.0.1",30).addDnsServer("198.18.0.2").addRoute("0.0.0.0",0)
                .addDisallowedApplication(getPackageName()).establish();
            if(tun==null || cancelled) return;
            forwarding=TProxyService.TProxyStartService(config.getAbsolutePath(),tun.getFd());
            Thread.sleep(350);
            if(!forwarding || !TProxyService.TProxyIsRunning() || cancelled) return;
            started=SystemClock.elapsedRealtime();
            message="Connected · "+Home.NAMES[index];
            notifications.notify(1,notice(message));
            error="Tunnel interrupted. Tap to reconnect.";
            int missed=0;
            while(!cancelled && engine.isAlive() && TProxyService.TProxyIsRunning()) {
                Thread.sleep(750);
                if(++missed>=8) {
                    if(!socksReady(port)) break;
                    missed=0;
                }
            }
        } catch(Exception | LinkageError e) {
            android.util.Log.e("WeePeeN",e.getClass().getSimpleName());
        } finally {
            if(forwarding) TProxyService.TProxyStopService();
            if(tun!=null) try { tun.close(); } catch(IOException ignored) {}
            if(engine!=null) engine.destroyForcibly();
            final String result=error;
            new Handler(Looper.getMainLooper()).post(()->{
                started=0;
                busy=false;
                message=cancelled ? "Disconnected" : result;
                stopForeground(STOP_FOREGROUND_REMOVE);
                stopSelf();
            });
        }
    }
    private void cancel(){
        cancelled=true;
        if(busy) message="Disconnecting…";
        else stopSelf();
    }
    @Override public void onRevoke(){ cancel(); }
    @Override public void onDestroy(){ cancelled=true; super.onDestroy(); }
}
