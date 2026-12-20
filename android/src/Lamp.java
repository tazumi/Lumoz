package local.lumoz;

import android.bluetooth.*;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.*;
import android.util.Log;
import java.util.UUID;
import java.util.function.Consumer;

final class Lamp extends BluetoothGattCallback {
    private static final String ADDRESS = DeviceConfig.ADDRESS;
    private static final UUID SERVICE = UUID.fromString("0000fff0-0000-1000-8000-00805f9b34fb");
    private static final UUID CONTROL = UUID.fromString("0000fff3-0000-1000-8000-00805f9b34fb");
    private static final String FAILED = "No connection. Close Lotus LampX and try again.";
    private static final Handler ui = new Handler(Looper.getMainLooper());
    private static Lamp active;
    private final Consumer<String> callback;
    private final byte[] data;
    private BluetoothGatt connection;
    private final Runnable timeout = () -> finish(FAILED);

    static boolean allowed(Context c) {
        return c.checkSelfPermission(android.Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED;
    }
    private Lamp(String key, Consumer<String> callback) {
        this.callback = callback;
        data = Packet.encode(key);
    }
    static void send(Context c, String key, Consumer<String> done) {
        if (ADDRESS.isEmpty()) { done.accept("Set LOTUS_ADDRESS in devices.properties and rebuild."); return; }
        if (active != null) { done.accept("Busy. Try again."); return; }
        if (!allowed(c)) { done.accept("Open Lumoz to allow Bluetooth"); return; }
        Lamp job = active = new Lamp(key, done);
        try {
            BluetoothAdapter adapter = c.getSystemService(BluetoothManager.class).getAdapter();
            if (adapter == null || !adapter.isEnabled()) { job.finish("Turn on Bluetooth"); return; }
            ui.postDelayed(job.timeout, 7500);
            job.connection = adapter.getRemoteDevice(ADDRESS).connectGatt(
                c.getApplicationContext(), false, job, BluetoothDevice.TRANSPORT_LE,
                BluetoothDevice.PHY_LE_1M_MASK, ui);
            if (job.connection == null) job.finish(FAILED);
        } catch (RuntimeException e) { job.finish(FAILED); }
    }

    @Override public void onConnectionStateChange(BluetoothGatt g, int status, int state) {
        if (this != active) return;
        try {
            if (status != 0 || state != BluetoothProfile.STATE_CONNECTED || !g.discoverServices()) finish(FAILED);
        } catch (RuntimeException e) { finish(FAILED); }
    }
    @Override public void onServicesDiscovered(BluetoothGatt g, int status) {
        if (this != active) return;
        try {
            BluetoothGattService service = g.getService(SERVICE);
            BluetoothGattCharacteristic ch = service == null ? null : service.getCharacteristic(CONTROL);
            if (status != 0 || ch == null) { finish(FAILED); return; }
            ch.setWriteType(BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT);
            ch.setValue(data);
            if (!g.writeCharacteristic(ch)) finish(FAILED);
        } catch (RuntimeException e) { finish(FAILED); }
    }
    @Override public void onCharacteristicWrite(BluetoothGatt g, BluetoothGattCharacteristic c, int status) {
        if (this != active) return;
        Log.i("Lumoz", "GATT " + status + " command " + data[2]);
        finish(status == 0 ? null : FAILED);
    }
    private void finish(String error) {
        if (this != active) return;
        active = null;
        ui.removeCallbacks(timeout);
        if (connection != null) {
            try { connection.disconnect(); } catch (RuntimeException ignored) {}
            try { connection.close(); } catch (RuntimeException ignored) {}
        }
        callback.accept(error);
    }
}
