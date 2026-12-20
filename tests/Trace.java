package local.lumoz;

import java.util.HexFormat;

public class Trace {
    private static void check(String key,String expected){
        String hex=HexFormat.of().formatHex(Packet.encode(key));
        if(!hex.equals(expected)) throw new AssertionError(key+" "+hex);
    }
    public static void main(String[] args) {
        check("on","7e0704ff00010201ef");
        check("off","7e07040000000201ef");
        check("b92","7e04015c05ff0201ef");
        check("b100","7e04016405ff0201ef");
        check("w75","7e0705024b190201ef");
        for (String invalid:new String[]{"b0","b101","w101","-1","unknown"}){
            try {
                Packet.encode(invalid);
                throw new AssertionError(invalid);
            } catch (IllegalArgumentException expected) {}
        }
        System.out.println("Android trace checks passed");
    }
}
