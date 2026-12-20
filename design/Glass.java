import java.awt.*;
import java.awt.geom.*;
import java.awt.image.*;
import java.io.*;
import java.nio.file.*;
import javax.imageio.ImageIO;
import static java.lang.Math.*;

// One set of optical layers for the Android home screen and the Windows layered window.
// All dimensions are in logical pixels; rasterization is done at 3x.
public class Glass {
    static final int W=320,H=148,S=3;
    static final String[] names={"Tide","Honey","Mint","Pearl"};
    static Graphics2D g;
    static Color c(int rgb,int alpha) {return new Color(rgb>>16&255,rgb>>8&255,rgb&255,alpha);}
    static Color c(int rgb) {return c(rgb,255);}
    static final int WHITE=0xffffff,INK=0x193954;
    static void smooth(Graphics2D p){
        p.setRenderingHint(RenderingHints.KEY_ANTIALIASING,RenderingHints.VALUE_ANTIALIAS_ON);
        p.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        p.setRenderingHint(RenderingHints.KEY_FRACTIONALMETRICS,RenderingHints.VALUE_FRACTIONALMETRICS_ON);
    }
    static RoundRectangle2D box(double x,double y,double w,double h,double r){
        return new RoundRectangle2D.Double(x,y,w,h,2*r,2*r);
    }
    static void fill(Shape s,Paint p){g.setPaint(p);g.fill(s);}
    static void line(Shape s,Paint p,double t){
        g.setPaint(p);g.setStroke(new BasicStroke((float)t,BasicStroke.CAP_ROUND,BasicStroke.JOIN_ROUND));g.draw(s);
    }
    static Paint grad(double x,double y,double u,double v,Color... colors) {
        float[] stops=new float[colors.length];
        for (int i=0;i<stops.length;i++) stops[i]=(float)i/(stops.length-1);
        return new LinearGradientPaint((float)x,(float)y,(float)u,(float)v,stops,colors);
    }
    static void glow(int x,int y,int radius,int rgb,int a) {
        fill(new Ellipse2D.Double(x-radius,y-radius,radius*2,radius*2),
            new RadialGradientPaint(x,y,radius,new float[]{0,.53f,1},new Color[]{c(rgb,a),c(rgb,a/3),c(rgb,0)}));
    }
    static void type(String label,double x,double y,double size,int color,boolean bold) {
        Font f=new Font(bold?"Segoe UI Semibold":"Segoe UI",Font.PLAIN,1).deriveFont((float)size);
        GlyphVectorHelper.draw(f,label,x,y,color);
    }
    static class GlyphVectorHelper {
        static void draw(Font font,String s,double x,double y,int color){
            Shape glyphs=font.createGlyphVector(g.getFontRenderContext(),s).getOutline();
            Rectangle2D b=glyphs.getBounds2D();
            fill(AffineTransform.getTranslateInstance(x-b.getCenterX(),y-b.getCenterY()).createTransformedShape(glyphs),c(color));
        }
    }
    static void glass(double x,double y,double w,double h,double r,int tint,int opacity,boolean dark) {
        for(int i=10;i>=1;i--){
            double d=i*.56;
            fill(box(x-d,y+3-d*.4,w+2*d,h+d,r+d),c(dark?0x02071c:0x452a17,3+(10-i)/2));
        }
        Shape shape=box(x,y,w,h,r);
        fill(shape,c(tint,opacity));
        fill(shape,grad(x,y,x+5,y+h,c(WHITE,dark?54:99),c(WHITE,9),c(WHITE,0),c(0x0b2643,13),c(WHITE,47)));
        line(box(x+1.6,y+1.6,w-3.2,h-3.2,r-1.6),grad(x,y,x,y+h,c(WHITE,53),c(WHITE,0),c(WHITE,36)),1.6);
        line(shape,grad(x,y,x+w,y+h,c(WHITE,242),c(WHITE,75),c(WHITE,30),c(WHITE,200)),1.05);
        line(new Line2D.Double(x+r*.86,y+.8,x+w-r,y+.8),grad(x,y,x+w,y,c(WHITE,0),c(WHITE,178),c(WHITE,0)),.85);
    }
    static void power(double x,double y,double r,int rgb){
        line(new Arc2D.Double(x-r,y-r+1,r*2,r*2,130,280,Arc2D.OPEN),c(rgb),r*.22);
        line(new Line2D.Double(x,y-r*1.08,x,y),c(rgb),r*.22);
    }
    static void sun(double x,double y,double r,int rgb){
        line(new Ellipse2D.Double(x-r*.5,y-r*.5,r,r),c(rgb),1.55);
        for(int i=0;i<8;i++){
            double a=PI*i/4,dx=r*cos(a),dy=r*sin(a);
            line(new Line2D.Double(x+dx*.79,y+dy*.79,x+dx,y+dy),c(rgb),1.45);
        }
    }
    static void shell(int a,int b,int d,int left,int right) {
        var shape=box(2,2,W-4,H-4,33);
        fill(shape,grad(12,5,285,182,c(a,232),c(b,218),c(d,229)));
        g.setClip(shape);
        glow(54,5,126,left,153);glow(265,148,142,right,178);
        line(new CubicCurve2D.Double(-35,171,122,84,190,130,365,-43),c(WHITE,11),44);
        line(shape,grad(5,2,80,H,c(WHITE,105),c(WHITE,0),c(WHITE,37)),6);
        g.setClip(null);
        line(shape,grad(2,0,320,145,c(WHITE,238),c(WHITE,56),c(WHITE,45),c(WHITE,210)),1.3);
    }
    static final int[] levels={10,25,50,75,100};
    static void tide(){
        shell(0x0b1120,0x112041,0x1042a7,0x3676cc,0x328bff);
        sun(33,39,11,0xdbeeff);
        type("Lumoz",86,39,21,WHITE,true);
        glass(147,16,76,46,23,0x277bf8,243,true);
        power(168,39,7,WHITE);type("On",197,39,16,WHITE,true);
        glass(231,16,72,46,23,0x101c3b,146,true);
        type("Off",267,39,16,WHITE,true);
        glass(16,78,288,53,26,0x071531,149,true);
        for(int i=0;i<5;i++){
            double x=44+i*58;
            type(levels[i]+"%",x,105,14.7,WHITE,true);
            if(i<4)line(new Line2D.Double(x+29,97,x+29,113),c(WHITE,65),.9);
        }
    }
    static void honey(){
        shell(0xffecd4,0xffc073,0xf28936,0xfff0c4,0xff7621);
        int ink=0x582607;
        glass(15,14,100,55,26,0xff620a,255,false);
        power(42,41,9,0x401900);type("On",81,41,18,0x401900,true);
        glass(15,79,100,55,26,0xfff6dc,167,false);
        type("Off",65,106,18,ink,true);
        for(int i=0;i<4;i++){
            int x=133+(i%2)*89,y=16+(i/2)*63;
            glass(x,y,82,53,20,0xffefcf,143,false);
            sun(x+19,y+26,6+i*1.2,ink);
            type((25+i*25)+"%",x+53,y+26,15,ink,true);
        }
    }
    static void mint(){
        shell(0x12342e,0x155345,0x0b383e,0x21a680,0x1e8e91);
        glass(15,15,131,53,26,0x9fffe0,241,false);
        power(59,41,9,0x09392f);type("On",99,41,18,0x09392f,true);
        glass(154,15,151,53,26,0x05342d,170,true);
        type("Off",230,41,18,WHITE,true);
        for(int i=0;i<5;i++){
            int x=16+i*59;
            type(levels[i]+"%",x+26,120,14.5,WHITE,true);
            glass(x+2,92-i*3,47,9+i*3,4,0x82ffdb,100+36*i,true);
        }
    }
    static void pearl(){
        shell(0xfff8ec,0xd5e6f7,0x94bde5,0xfff4d0,0x76a8eb);
        glass(14,15,116,118,30,0xeff8ff,95,false);
        for(int i=0;i<2;i++){
            int x=72,y=46+i*56;
            if(i==0)glass(20,21,104,50,24,0x193f6d,255,true);
            type(i==0?"On":"Off",x,y,17,i==0?WHITE:INK,true);
        }
        sun(162,40,9,INK);type("Brightness",235,40,16,INK,true);
        glass(145,66,159,65,27,0xf2f9ff,158,false);
        for(int i=0;i<3;i++){
            type(new String[]{"10%","50%","100%"}[i],172+52*i,98,14,INK,true);
            if(i<2) line(new Line2D.Double(198+52*i,89,198+52*i,107),c(INK,44),1);
        }
    }
    // Both rows are always visible. Each level belongs to the power pair beside it.
    static final String[] controls = {"Dot","Swatches","Spectrum","Chevron"};
    static final int[] colors = {0xff1a1a,0xff8822,0xffd8a8,0xfff2dc,0xffffff,0xadebff,
        0x00ce81,0x00e3de,0x337dff,0x904bff,0xff579d};
    static void jewel(double x,double y,double r,int rgb){
        fill(new Ellipse2D.Double(x-r-.65,y-r+.4,2*r+1.3,2*r+1.4),c(0x10233c,55));
        Shape bead=new Ellipse2D.Double(x-r,y-r,2*r,2*r);
        fill(bead,c(rgb));
        fill(bead,grad(x,y-r,x+1,y+r,c(WHITE,130),c(WHITE,8),c(0x152338,8),c(0x152338,35)));
        line(bead,grad(x,y-r,x,y+r,c(WHITE,240),c(WHITE,90)),.9);
    }
    static void control(int option,int ink){
        switch(option) {
            case 4: jewel(103,87,6.6,0);break;
            case 5: jewel(103,87,6.6,WHITE);break;
            case 0: jewel(103,87,6.6,colors[0]);break;
            case 1:
                jewel(97,87,5.5,0xff9967);
                jewel(104,87,5.5,0xa48aff);
                jewel(111,87,5.5,0x5bcfdb);
                break;
            case 2:
                Shape strip=box(92,83,24,8,4);
                fill(strip,grad(92,87,116,87,c(0xff9371),c(0xffcf70),c(0x70d7cf),c(0x6199fc),c(0xab73ef)));
                line(strip,c(WHITE,195),.85);
                break;
            case 3:
                line(new Line2D.Double(95,85,99.5,89.5),c(ink,212),1.7);
                line(new Line2D.Double(99.5,89.5,104,85),c(ink,212),1.7);
                break;
        }
    }
    static void palette(int ink){
        for(int j=0;j<colors.length;j++) jewel(140+j%6*30,91+j/6*28,10,colors[j]);
        line(new Ellipse2D.Double(280,109,20,20),c(ink,95),1);
        line(new Line2D.Double(285.5,119,294.5,119),c(ink,220),1.7);
        line(new Line2D.Double(290,114.5,290,123.5),c(ink,220),1.7);
    }
    static void dual(int i,int option,boolean showColors) {
        switch(i) {
            case 0: shell(0x0b1120,0x112041,0x1042a7,0x3676cc,0x328bff); break;
            case 1: shell(0xffecd4,0xffc073,0xf28936,0xfff0c4,0xff7621); break;
            case 2: shell(0x12342e,0x155345,0x0b383e,0x21a680,0x1e8e91); break;
            case 3: shell(0xfff8ec,0xd5e6f7,0x94bde5,0xfff4d0,0x76a8eb); break;
        }
        boolean dark=i==0 || i==2;
        int ink=dark?WHITE:i==1?0x502400:INK;
        int accent=new int[]{0x2269e3,0xff7214,0x9fffe0,0x193f6d}[i];
        int active=new int[]{WHITE,0x401900,0x09392f,WHITE}[i];
        int base=new int[]{0x0a1735,0xfff3d9,0x05342d,0xf8fcff}[i];
        line(new Line2D.Double(14,74,306,74),grad(14,74,306,74,c(ink,0),c(ink,65),c(ink,65),c(ink,0)),.8);
        for(int row=0;row<2;row++){
            int y=row*66;
            type(row==0?"Lotus":"SkyDIMO",row==0?40:54,y+21,15,ink,true);
            if(row==1) control(option,ink);
            glass(15,y+35,47,30,15,accent,250,dark);
            type("On",38.5,y+50,14,active,true);
            glass(66,y+35,48,30,15,base,155,dark);
            type("Off",90,y+50,14,ink,true);
            if(row==1 && showColors){palette(ink);continue;}
            for(int j=0;j<5;j++){
                int x=145+35*j;
                int h=4+j*3;
                int bar=dark?(i==0?0xc1e1ff:0x9dffdb):i==1?0x843200:0x275885;
                fill(box(x-9,y+36-h,18,h,3),c(bar,154+24*j));
                type(levels[j]+"%",x,y+50,12.5,ink,true);
            }
        }
    }
    static BufferedImage desktop(int style,int option,boolean open){
        BufferedImage img=new BufferedImage(W*S,H*S,BufferedImage.TYPE_INT_ARGB_PRE);
        g=img.createGraphics();smooth(g);g.scale(S,S);
        dual(style,option,open);g.dispose();
        return img;
    }
    static void pixels(OutputStream out,BufferedImage img,int x,int y,int w,int h)throws IOException{
        int[] pixels=((DataBufferInt)img.getRaster().getDataBuffer()).getData();
        for(int j=y*S;j<(y+h)*S;j++)for(int k=x*S;k<(x+w)*S;k++){
            int p=pixels[j*W*S+k];
            out.write(p);out.write(p>>8);out.write(p>>16);out.write(p>>24);
        }
    }
    public static void main(String[] args) throws Exception {
        File png=new File("android/res/drawable-nodpi"), raw=new File("art");
        png.mkdirs();raw.mkdirs();
        new File("release").mkdirs();
        for(boolean compare:new boolean[]{false,true}){
        BufferedImage sheet=new BufferedImage(1480,compare?1210:828,BufferedImage.TYPE_INT_RGB);
        Graphics2D layout=sheet.createGraphics();smooth(layout);layout.scale(2,2);
        layout.setPaint(grad(0,0,740,605,c(0xe4e8f4),c(0xfaf2e6),c(0xd2e6ef)));
        layout.fillRect(0,0,740,605);
        for(int i=0;i<(compare?5:4);i++){
            BufferedImage img;
            if(compare) img=desktop(3,i%4,i==4);
            else {
            img=new BufferedImage(W*S,H*S,BufferedImage.TYPE_INT_ARGB_PRE);
            g=img.createGraphics();smooth(g);g.scale(S,S);
            switch(i){case 0:tide();break;case 1:honey();break;case 2:mint();break;case 3:pearl();}
            g.dispose();
            String file=names[i].toLowerCase(java.util.Locale.ROOT);
            ImageIO.write(img,"png",new File(png,file+".png"));
            img=desktop(i,0,false);
            try(var out=new BufferedOutputStream(new FileOutputStream(new File(raw,file+".bgra")))){
                pixels(out,desktop(i,-1,false),0,0,W,H);
                // Black and white renders let Windows tint the dot while keeping the highlights.
                for(int j:new int[]{4,1,2,3,5})pixels(out,desktop(i,j,false),89,75,31,24);
                pixels(out,desktop(i,-1,true),124,76,184,59);
            }
            }
            int x=i==4?210:32+356*(i%2),y=43+193*(i/2);
            g=layout;
            type(!compare?names[i]:i==4?"Quick colors":controls[i],x+160,y-15,15,INK,true);
            for(int j=14;j>=1;j--)fill(box(x-j*.4+4,y+7-j*.25,312+j*.8,140+j*.6,34),c(0x172b41,3));
            layout.setRenderingHint(RenderingHints.KEY_INTERPOLATION,RenderingHints.VALUE_INTERPOLATION_BICUBIC);
            layout.drawImage(img,x,y,W,H,null);
        }
        layout.dispose();
        ImageIO.write(sheet,"png",new File(compare?"release/Lumoz-Colors.png":"release/Lumoz-Duo.png"));
        }
    }
}
