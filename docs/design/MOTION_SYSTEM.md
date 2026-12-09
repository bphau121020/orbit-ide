# Orbit IDE — Motion System v1.3.0

## Tokens

| Token | Value | Use |
| :--- | :--- | :--- |
| `motion.standard` | `300ms` | Hover, border/background, tab, tree, row, card, dropdown, tooltip, popover, modal và toast transitions. |
| `motion.press` | `80ms` | Press feedback bằng opacity/transform nhẹ. |
| `motion.easing` | `cubic-bezier(0.2, 0.8, 0.2, 1)` | Easing chuẩn cho tương tác. |
| `motion.reduced` | `0ms` | Reduced Motion setting hoặc `prefers-reduced-motion`. |

## Rules

- Không dùng `transition: all`.
- Không animate editor typing, scrolling, panel resize hoặc layout nặng.
- Không dùng animation library, CDN, polling nền hoặc `will-change` toàn cục.
- Orb chỉ dùng animation hữu hạn khi event state yêu cầu; document hidden và reduced motion chuyển về static fallback.
- Action thực thi ngay, không chờ transition kết thúc.
- Toast pause auto-dismiss khi hover/focus; Error và Action required persistent cho tới khi người dùng đóng hoặc xử lý.

## Accessibility

- Mọi component tương tác giữ `:focus-visible`.
- `prefers-reduced-motion` và setting `reducedMotion` cùng đặt duration về `0ms`.
- Animation không phải kênh duy nhất truyền tải trạng thái; status badge, text và live region vẫn được render.
