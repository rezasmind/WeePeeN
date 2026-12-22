import java.net.*;
import java.io.*;

// Run as a separate Android UID via app_process. No explicit SOCKS configuration.
public class Trace {
    public static void main(String[] args) throws Exception {
        URLConnection connection = new URL("https://www.cloudflare.com/cdn-cgi/trace").openConnection(Proxy.NO_PROXY);
        connection.setConnectTimeout(15000);
        connection.setReadTimeout(15000);
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(connection.getInputStream()))) {
            String line;
            while ((line = reader.readLine()) != null) {
                if (line.startsWith("warp=") || line.startsWith("loc=")) System.out.println(line);
            }
        }
    }
}
