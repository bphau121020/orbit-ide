# PERFORMANCE_STRATEGY — ARCH-002

## 1. Nguyên tắc

- Không block UI thread bằng network hoặc disk I/O.
- Tái sử dụng async runtime upstream (không thêm runtime thứ hai nếu không cần).
- Bounded channels và queues.
- Streaming backpressure.
- Batch UI updates khi phù hợp.
- Event-driven state updates.
- Virtualized lists/tables nếu cần.
- Lazy initialization.
- Bounded caches.
- Cancellation propagation.
- Cleanup subscriptions/tasks khi view đóng.
- Không continuous polling mặc định.

## 2. UI thread boundaries

- UI thread (GPUI main): render, input, shell events.
- Background task: network provider calls, agent tool execution, DB IO.
- Bounded channels giữa UI và background.

## 3. Performance baseline plan (đo sau này tại nhà)

- Cold startup, warm startup, idle RAM, idle CPU.
- Editor typing latency, scroll frame time.
- File opening, workspace switching.
- Terminal responsiveness, large project handling.
- AI streaming UI, notification animation, Orb lifecycle.

Không đưa performance target thành kết quả benchmark. Không dùng số liệu giả định.

## 4. Unverified assumptions

- Thu thập metric cụ thể chưa xác định công cụ (chưa có native build).
- Hiệu năng native so với Zed chưa đo được.
