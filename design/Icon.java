import java.awt.*;
import java.awt.geom.*;
import java.awt.image.BufferedImage;
import java.io.*;
import java.nio.*;
import java.nio.file.*;
import javax.imageio.ImageIO;

// Generate with javac -d <temp> design/Glass.java design/Icon.java
// and java -cp <temp> Icon design/Lumoz.ico
public class Icon extends Glass {
    static BufferedImage render(int size) {
        var image = new BufferedImage(size, size, BufferedImage.TYPE_INT_ARGB);
        g = image.createGraphics();
        smooth(g);
        g.scale(size / 256.0, size / 256.0);
        Shape tile = box(6, 6, 244, 244, 58);
        fill(tile, grad(30, 8, 205, 244, c(0x244787), c(0x101946), c(0x163376)));
        g.setClip(tile);
        glow(18, 194, 179, 0x008cff, 147);
        glow(234, 24, 152, 0x9b64ff, 131);
        glow(142, 245, 128, 0x00dffa, 112);
        fill(new Ellipse2D.Double(-280,-267,640,386), grad(24,8,90,121,c(WHITE,52),c(WHITE,5)));
        g.setClip(null);
        if (size >= 32) {
            line(tile, grad(20,12,215,252,c(WHITE,217),c(0x84baff,53),c(0x99faff,167)),3);
        }

        // The luminous L doubles as the stem of the power switch.
        Shape ring = new Arc2D.Double(49, 56, 158, 158, 130, 280, Arc2D.OPEN);
        Path2D stem = new Path2D.Double();
        stem.moveTo(125, 45);
        stem.lineTo(125, 125);
        stem.quadTo(125, 137, 137, 137);
        stem.lineTo(154, 137);
        int width = size < 24 ? 30 : 24;
        if (size >= 32) {
            for (int i = 12; i >= 1; i--) {
                line(ring, c(0x2cdfff, 9), width + i*4);
                line(stem, c(0xffac49, 8), width + i*3);
            }
        }
        line(ring, grad(66,74,177,214,c(0xffffff),c(0x95f6ff),c(0x48cbff)),width);
        line(stem, grad(125,45,144,137,c(0xfffce4),c(0xffdb82),c(0xffab37)),width);
        g.dispose();
        return image;
    }

    public static void main(String[] args) throws IOException {
        int[] sizes = {16, 20, 24, 32, 40, 48, 64, 96, 128, 256};
        ByteBuffer table = ByteBuffer.allocate(6 + sizes.length * 16).order(ByteOrder.LITTLE_ENDIAN);
        table.putShort((short)0).putShort((short)1).putShort((short)sizes.length);
        ByteArrayOutputStream data = new ByteArrayOutputStream();
        for (int size : sizes) {
            int offset = data.size();
            BufferedImage image = render(size);
            ImageIO.write(image, "png", data);
            table.put((byte)size).put((byte)size).putShort((short)0);
            table.putShort((short)1).putShort((short)32);
            table.putInt(data.size()-offset).putInt(table.capacity()+offset);
            if (args.length > 1) ImageIO.write(image, "png", new File(args[1],size+".png"));
        }
        try (OutputStream out = Files.newOutputStream(Path.of(args[0]))) {
            out.write(table.array());
            data.writeTo(out);
        }
    }
}
