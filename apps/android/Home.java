package com.weepeen.app;

import android.app.*;
import android.content.*;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.net.VpnService;
import android.os.*;
import android.view.*;
import android.widget.*;
import java.util.Locale;

public final class Home extends Activity {
    static final String[] CODES = {"AUTO","US","GB","NL","FI","FR","GR","DE","CA","JP","SG","SE","ES","IT","CH"};
    static final String[] NAMES = {"Smart fastest","United States","United Kingdom","Netherlands","Finland","France","Greece","Germany","Canada","Japan","Singapore","Sweden","Spain","Italy","Switzerland"};
    private final Handler ui = new Handler(Looper.getMainLooper());
    private TextView timer, status, power, country, hint;
    private int selected;
    private boolean requesting;
    private static final int MINT = 0xff72f1db, MUTED = 0xffafc5e1;

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }
    private TextView label(LinearLayout parent, String text, int size, int color, int height) {
        TextView t = new TextView(this);
        t.setGravity(Gravity.CENTER);
        t.setTextSize(size);
        t.setTextColor(color);
        t.setText(text);
        parent.addView(t,-1,dp(height));
        return t;
    }
    private GradientDrawable surface(int top, int base, int radius) {
        GradientDrawable g = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,new int[]{top,base});
        g.setCornerRadius(dp(radius));
        g.setStroke(dp(1),0x445fcaf7);
        return g;
    }
    @Override public void onCreate(Bundle bundle) {
        super.onCreate(bundle);
        selected = getPreferences(0).getInt("country",0);
        ScrollView root = new ScrollView(this);
        root.setFillViewport(true);
        root.setBackgroundColor(0xff061023);
        root.setOnApplyWindowInsetsListener((v,i)->{
            v.setPadding(i.getSystemWindowInsetLeft(),i.getSystemWindowInsetTop(),i.getSystemWindowInsetRight(),i.getSystemWindowInsetBottom());
            return i;
        });
        LinearLayout body = new LinearLayout(this);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setGravity(Gravity.CENTER_HORIZONTAL);
        body.setPadding(dp(24),dp(12),dp(24),dp(18));
        root.addView(body,-1,-2);
        TextView brand = label(body,"  WeePeeN",21,Color.WHITE,54);
        brand.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
        brand.setTypeface(Typeface.DEFAULT_BOLD);
        android.graphics.drawable.Drawable icon = getApplicationInfo().loadIcon(getPackageManager());
        icon.setBounds(0,0,dp(34),dp(34));
        brand.setCompoundDrawables(icon,null,null,null);
        timer = label(body,"",36,Color.WHITE,70);
        timer.setTypeface(Typeface.MONOSPACE);
        status = label(body,"",16,MUTED,48);
        FrameLayout ring = new FrameLayout(this);
        ring.setBackground(surface(0xff122b4a,0xff081429,115));
        LinearLayout.LayoutParams orbit = new LinearLayout.LayoutParams(dp(216),dp(216));
        orbit.setMargins(0,dp(18),0,dp(18));
        body.addView(ring,orbit);
        power = new Button(this) {
            private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
            @Override protected void onDraw(Canvas canvas) {
                float x=getWidth()/2f, y=getHeight()/2f, r=dp(27);
                stroke.setStyle(Paint.Style.STROKE);
                stroke.setStrokeCap(Paint.Cap.ROUND);
                stroke.setStrokeWidth(dp(5));
                stroke.setColor(getCurrentTextColor());
                canvas.drawArc(x-r,y-r,x+r,y+r,-56,292,false,stroke);
                canvas.drawLine(x,y-r-dp(4),x,y-dp(3),stroke);
            }
        };
        power.setTextColor(Color.WHITE);
        power.setBackground(surface(0xff316399,0xff121e37,86));
        ring.addView(power,new FrameLayout.LayoutParams(dp(162),dp(162),Gravity.CENTER));
        power.setOnClickListener(v -> {
            if (Tunnel.busy) { startService(new Intent(this,Tunnel.class).setAction("stop")); return; }
            Intent consent = VpnService.prepare(this);
            if (consent == null) connect();
            else { requesting = true; startActivityForResult(consent, 1); }
        });
        hint = label(body,"",15,MUTED,62);
        ImageView globe = new ImageView(this);
        globe.setImageResource(R.drawable.globe);
        globe.setScaleType(ImageView.ScaleType.FIT_END);
        body.addView(globe,new LinearLayout.LayoutParams(-1,dp(125),1f));
        country = label(body,"",18,Color.WHITE,68);
        country.setBackground(surface(0xff193654,0xff0e213b,24));
        country.setOnClickListener(v -> new AlertDialog.Builder(this).setTitle("Exit location")
            .setSingleChoiceItems(NAMES,selected,(d,n)->{
                selected=n;
                getPreferences(0).edit().putInt("country",n).apply();
                d.dismiss();
                update();
            }).show());
        setContentView(root);
    }

    private void connect() {
        startForegroundService(new Intent(this,Tunnel.class).putExtra("country",selected));
    }
    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request,result,data);
        requesting=false;
        if(request==1 && result==RESULT_OK) connect();
        else Tunnel.message="VPN permission declined";
    }
    private void update() {
        boolean busy = Tunnel.busy;
        long start = Tunnel.started;
        long seconds = start==0 ? 0 : (SystemClock.elapsedRealtime()-start)/1000;
        timer.setText(String.format(Locale.ROOT,"%02d:%02d:%02d",seconds/3600,seconds/60%60,seconds%60));
        status.setText(Tunnel.message);
        status.setTextColor(start!=0 ? MINT : MUTED);
        power.setTextColor(start!=0 ? MINT : Color.WHITE);
        power.setContentDescription(busy ? "Disconnect" : "Connect");
        power.setEnabled(!requesting);
        country.setEnabled(!busy);
        country.setText(NAMES[selected] + (busy ? "" : "   ›"));
        hint.setText(busy ? "Tap to disconnect" : "Tap to connect all apps through Aether");
    }
    private final Runnable tick=new Runnable() {
        public void run(){ update(); ui.postDelayed(this,500); }
    };
    @Override public void onResume(){ super.onResume(); tick.run(); }
    @Override public void onPause(){ ui.removeCallbacks(tick); super.onPause(); }
}
