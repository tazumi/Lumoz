package local.lumoz;

import android.app.Activity;
import android.appwidget.AppWidgetManager;
import android.content.*;
import android.os.Bundle;
import android.provider.Settings;
import android.view.*;
import android.widget.*;

public final class MainActivity extends Activity {
    private LinearLayout body;
    private Button add;
    private TextView status;
    private final Button[] tabs=new Button[4];
    private FrameLayout panel;
    private SeekBar brightness,warmth;
    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }
    private TextView text(String value, int size) {
        TextView v = new TextView(this);
        v.setText(value);
        v.setTextSize(size);
        v.setTextColor(0xffeef2ff);
        v.setPadding(0,dp(14),0,dp(6));
        body.addView(v);
        return v;
    }
    private void run(String key) {
        if (!Lamp.allowed(this)) { permission(); return; }
        status.setText("Connecting…");
        Widget.execute(this,key,this::sync);
    }
    private SeekBar fine(String prefix, int start, int min) {
        TextView line = text(Widget.label(prefix+start),16);
        SeekBar bar = new SeekBar(this);
        bar.setMin(min);
        bar.setMax(100);
        bar.setProgress(start);
        bar.setContentDescription(prefix.equals("w") ? "Warmth" : "Brightness");
        body.addView(bar,-1,dp(42));
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            boolean dragging;
            @Override public void onProgressChanged(SeekBar s,int n,boolean user) {
                line.setText(Widget.label(prefix+n));
                if (user && !dragging) run(prefix+n);
            }
            @Override public void onStartTrackingTouch(SeekBar s) { dragging=true; }
            @Override public void onStopTrackingTouch(SeekBar s) { dragging=false; run(prefix+s.getProgress()); }
        });
        return bar;
    }
    private void permission() {
        if (Widget.prefs(this).getBoolean("asked",false) &&
                !shouldShowRequestPermissionRationale(android.Manifest.permission.BLUETOOTH_CONNECT)) {
            startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                android.net.Uri.parse("package:"+getPackageName())));
        } else {
            Widget.prefs(this).edit().putBoolean("asked",true).apply();
            requestPermissions(new String[]{android.Manifest.permission.BLUETOOTH_CONNECT},1);
        }
    }
    private void showFace() {
        int style=Widget.style(this);
        for(int i=0;i<4;i++) {
            tabs[i].setBackgroundResource(i==style?R.drawable.sun:R.drawable.dark);
            tabs[i].setTextColor(i==style?0xff102340:0xffe6eeff);
            tabs[i].setSelected(i==style);
        }
        if(panel.getWidth()==0) return;
        float scale=panel.getWidth()/320f;
        panel.getLayoutParams().height=Math.round(148*scale);
        panel.setBackgroundResource(Faces.ART[style]);
        panel.removeAllViews();
        for (int[] z:Faces.ZONES[style]) {
            TextView target=new TextView(this);
            String key=Widget.key(this,z[4]);
            target.setId(z[4]);
            target.setBackgroundResource(R.drawable.touch);
            target.setFocusable(true);
            target.setContentDescription(Widget.label(key));
            target.setOnClickListener(v->run(key));
            FrameLayout.LayoutParams lp=new FrameLayout.LayoutParams(Math.round(z[2]*scale),Math.round(z[3]*scale));
            lp.leftMargin=Math.round(z[0]*scale);
            lp.topMargin=Math.round(z[1]*scale);
            panel.addView(target,lp);
        }
    }
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        ScrollView scroll = new ScrollView(this);
        scroll.setOnApplyWindowInsetsListener((v,insets) -> {
            android.graphics.Insets edges = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            v.setPadding(edges.left,edges.top,edges.right,edges.bottom);
            return insets;
        });
        body = new LinearLayout(this);
        body.setPadding(dp(18),dp(10),dp(18),dp(20));
        body.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(body);
        setContentView(scroll);
        text("Lumoz",28);
        status=text("",15);
        panel=new FrameLayout(this);
        body.addView(panel,-1,dp(148));
        panel.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob)->{ if (r-l!=or-ol) showFace(); });
        text("Widget style",16);
        LinearLayout row=new LinearLayout(this);
        body.addView(row,-1,dp(48));
        for(int i=0;i<4;i++) {
            final int choice=i;
            Button button=tabs[i]=new Button(this);
            button.setText(Faces.NAMES[i]);
            button.setTextSize(14);
            button.setAllCaps(false);
            button.setPadding(0,0,0,0);
            button.setOnClickListener(v->{
                Widget.prefs(this).edit().putInt("style",choice).apply();
                showFace();
                Widget.refresh(this);
            });
            LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(0,-1,1);
            p.setMargins(dp(2),0,dp(2),0);
            row.addView(button,p);
        }
        add = new Button(this);
        add.setAllCaps(false);
        add.setTextColor(0xff102340);
        add.setBackgroundResource(R.drawable.sun);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1,dp(48));
        lp.topMargin = dp(12);
        body.addView(add,lp);
        add.setOnClickListener(v -> {
            if (!Lamp.allowed(this)) { permission(); return; }
            AppWidgetManager m = getSystemService(AppWidgetManager.class);
            if (!m.isRequestPinAppWidgetSupported() ||
                !m.requestPinAppWidget(new ComponentName(this,Widget.class),null,null))
                Toast.makeText(this,"Choose Lumoz in the home screen widget picker",Toast.LENGTH_LONG).show();
        });
        brightness=fine("b",100,1);
        warmth=fine("w",75,0);
        text("Release to send. Levels show the last settings used on this phone. Close Lotus LampX if the light is busy.",14);
        if (!Lamp.allowed(this) && state == null) permission();
    }
    private void sync() {
        status.setText(Lamp.allowed(this) ? Widget.last(this) : "Bluetooth permission required");
        brightness.setProgress(Widget.prefs(this).getInt("b",100));
        warmth.setProgress(Widget.prefs(this).getInt("w",75));
    }
    @Override protected void onResume() {
        super.onResume();
        refresh();
    }
    private void refresh() {
        add.setText(Lamp.allowed(this) ? "Add to Home screen" : "Allow Bluetooth access");
        sync();
        showFace();
        Widget.refresh(this);
    }
    @Override public void onRequestPermissionsResult(int code,String[] p,int[] result) {
        super.onRequestPermissionsResult(code,p,result);
        refresh();
    }
}
