package local.lumoz;

import android.app.PendingIntent;
import android.appwidget.*;
import android.content.*;
import android.os.Bundle;
import android.util.TypedValue;
import android.view.View;
import android.widget.*;
import static android.widget.RemoteViews.MARGIN_LEFT;
import static android.widget.RemoteViews.MARGIN_TOP;

public final class Widget extends AppWidgetProvider {
    static SharedPreferences prefs(Context c) { return c.getSharedPreferences("widget",0); }
    static String key(Context c,int id) { return c.getResources().getResourceEntryName(id); }
    static String label(String key) {
        if (key.equals("on")) return "Power on";
        if (key.equals("off")) return "Power off";
        return (key.startsWith("b") ? "Brightness " : "Warmth ") + key.substring(1) + "%";
    }
    static String last(Context c) { return prefs(c).getString("last","Ready"); }
    static int style(Context c) { return prefs(c).getInt("style",0); }
    private static void render(Context c,int widgetId,Bundle options) {
        int style=style(c);
        float scale=Math.min(options.getInt("appWidgetMinWidth",300)/320f,
                             options.getInt("appWidgetMaxHeight",139)/148f);
        if (scale<=0) scale=0.9f;
        int dp=TypedValue.COMPLEX_UNIT_DIP;
        RemoteViews v = new RemoteViews(c.getPackageName(),R.layout.glass);
        v.setViewLayoutWidth(R.id.face,320*scale,dp);
        v.setViewLayoutHeight(R.id.face,148*scale,dp);
        v.setInt(R.id.face,"setBackgroundResource",Faces.ART[style]);
        PendingIntent open = PendingIntent.getActivity(c,0,new Intent(c,MainActivity.class),PendingIntent.FLAG_IMMUTABLE);
        v.setOnClickPendingIntent(R.id.face,open);
        for (int id:Faces.IDS) v.setViewVisibility(id,View.GONE);
        for (int[] zone:Faces.ZONES[style]) {
            int id=zone[4];
            v.setViewVisibility(id,View.VISIBLE);
            v.setViewLayoutMargin(id,MARGIN_LEFT,zone[0]*scale,dp);
            v.setViewLayoutMargin(id,MARGIN_TOP,zone[1]*scale,dp);
            v.setViewLayoutWidth(id,zone[2]*scale,dp);
            v.setViewLayoutHeight(id,zone[3]*scale,dp);
            v.setContentDescription(id,label(key(c,id)));
            Intent action = new Intent(c,Widget.class).setAction("local.lumoz.SEND").putExtra("id",id);
            v.setOnClickPendingIntent(id,Lamp.allowed(c) ? PendingIntent.getBroadcast(c,id,action,PendingIntent.FLAG_IMMUTABLE) : open);
        }
        AppWidgetManager.getInstance(c).updateAppWidget(widgetId,v);
    }
    static void refresh(Context c) {
        AppWidgetManager m=AppWidgetManager.getInstance(c);
        for(int id:m.getAppWidgetIds(new ComponentName(c,Widget.class))) render(c,id,m.getAppWidgetOptions(id));
    }
    @Override public void onUpdate(Context c,AppWidgetManager m,int[] ids) { refresh(c); }
    @Override public void onAppWidgetOptionsChanged(Context c,AppWidgetManager m,int id,Bundle options) {render(c,id,options);}
    @Override public void onReceive(Context c, Intent i) {
        if (!"local.lumoz.SEND".equals(i.getAction())) { super.onReceive(c,i); return; }
        for (int id:Faces.IDS) if (id == i.getIntExtra("id",-1)) {
            PendingResult pending = goAsync();
            execute(c,key(c,id),() -> {
                Toast.makeText(c,last(c),Toast.LENGTH_SHORT).show();
                pending.finish();
            });
            return;
        }
    }
    static void execute(Context c,String key,Runnable finish) {
        Lamp.send(c,key,error -> {
            String result = error == null ? "Sent · " + label(key) : error;
            SharedPreferences.Editor edit=prefs(c).edit().putString("last",result);
            if(error==null && (key.startsWith("b")||key.startsWith("w")))
                edit.putInt(key.substring(0,1),Integer.parseInt(key.substring(1)));
            edit.apply();
            finish.run();
        });
    }
}
