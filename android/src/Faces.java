package local.lumoz;

final class Faces {
    static final String[] NAMES = {"Tide","Honey","Mint","Pearl"};
    static final int[] ART = {R.drawable.tide,R.drawable.honey,R.drawable.mint,R.drawable.pearl};
    static final int[] IDS = {R.id.on,R.id.off,R.id.b10,R.id.b25,R.id.b50,R.id.b75,R.id.b100};
    static final int[][][] ZONES = {
        {{146,12,80,54,R.id.on},{227,12,81,54,R.id.off},{15,76,58,58,R.id.b10},{73,76,58,58,R.id.b25},{131,76,58,58,R.id.b50},{189,76,58,58,R.id.b75},{247,76,58,58,R.id.b100}},
        {{13,12,105,60,R.id.on},{13,77,105,60,R.id.off},{131,13,86,59,R.id.b25},{220,13,86,59,R.id.b50},{131,76,86,59,R.id.b75},{220,76,86,59,R.id.b100}},
        {{12,12,137,59,R.id.on},{151,12,156,59,R.id.off},{13,77,59,61,R.id.b10},{72,77,59,61,R.id.b25},{131,77,59,61,R.id.b50},{190,77,59,61,R.id.b75},{249,77,59,61,R.id.b100}},
        {{15,16,114,58,R.id.on},{15,74,114,58,R.id.off},{146,66,52,65,R.id.b10},{198,66,52,65,R.id.b50},{250,66,52,65,R.id.b100}}
    };
}
