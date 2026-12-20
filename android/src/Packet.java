package local.lumoz;

final class Packet {
    static byte[] encode(String key) {
        if (key.equals("on") || key.equals("off")) {
            int p = key.equals("on") ? 1 : 0;
            return frame(7, 4, 255*p, 0, p);
        }
        if (!key.matches("[bw][0-9]{1,3}")) throw new IllegalArgumentException(key);
        int n = Integer.parseInt(key.substring(1));
        if (n > 100 || key.equals("b0")) throw new IllegalArgumentException(key);
        return key.startsWith("b") ? frame(4, 1, n, 5, 255) : frame(7, 5, 2, n, 100-n);
    }
    private static byte[] frame(int length, int command, int a, int b, int c) {
        return new byte[]{126, (byte)length, (byte)command, (byte)a, (byte)b, (byte)c, 2, 1, (byte)239};
    }
}
