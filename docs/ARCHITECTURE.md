# Architecture

`rainy75-rs` is organized as a clean two-crate Cargo workspace separating hardware protocol mechanics from the native desktop UI.

```mermaid
flowchart LR
    subgraph GUI["rainy75-gui (iced 0.13 + tray-icon)"]
        UI["Main UI Thread<br/>(iced Application + Canvas)"]
        Tray["Native Win32 System Tray<br/>(Event Callbacks)"]
        Sub["Event-Driven Subscription<br/>(Zero Timer Polling / 0% Idle CPU)"]
        UI <--> Sub
        Tray -->|UnboundedSender| Sub
    end

    subgraph Worker["Dedicated HID Worker Thread"]
        Loop["Command Loop + Unsolicited Poller<br/>(15s Battery / On-Demand 0x3F Preview)"]
    end

    subgraph Core["rainy75-core (Pure Rust)"]
        Client["Rainy75Client<br/>(2.4G Session, F7 Transactions, Barrier)"]
        Proto["Protocol Codec & Validators<br/>(0xBE..0xED, SUM16, Layout, Keycodes)"]
        WinHID["WinHidTransport<br/>(windows-sys Overlapped I/O)"]
        Client --> Proto
        Client --> WinHID
    end

    UI -->|"std::sync::mpsc (WorkerCommand)"| Loop
    Loop -->|"tokio bounded mpsc(64) (WorkerEvent)"| Sub
    Loop --> Client
    WinHID <-->|"USB 0x3075 / 2.4G 0x3071<br/>HID UP 0xFF60:0x61 (256B Report 0)"| HW["WOB Rainy75 V2"]
```

## Design Highlights

1. **Zero-C-Dependency Windows HID (`hid_win.rs`)**:
   - Uses `windows-sys` (`SetupDi*`, `HidD_*`, `HidP_GetCaps`, `CreateFileW`, Overlapped `ReadFile`/`WriteFile`, `CancelIoEx`, `GetOverlappedResult`) directly.
   - Guarantees IRP completion before stack unwinding on all error/timeout paths and uses aligned `Vec<u32>` buffers for `SP_DEVICE_INTERFACE_DETAIL_DATA_W`.
2. **Event-Driven Zero-Idle-Redraw GUI (`main.rs` / `tray.rs`)**:
   - No background `iced::time::every(...)` tick loop. Both worker events and Win32 tray callbacks push into async channels consumed by `Subscription::run`, achieving `0.00%` idle CPU and `~24.7 MB` Working Set when minimized to tray.
   - Bounded event channel (`64`) coalesces/drops excess `RealtimeRgb` frames if the UI is suspended, and hiding the window automatically halts `0x3F` polling.
3. **Peripheral Flash Safety (`device.rs`)**:
   - All profile JSON imports and macro/advanced-key mutations are fully validated *before* opening an `F7 00` write transaction.
   - Per-key RGB writes sort and coalesce contiguous LED ranges (e.g., 82 LEDs in 3 packets instead of 164).
   - Unconfirmed write timeouts or `F7 01` resume failures trigger a `transport_barrier` requiring clean reconnection.
