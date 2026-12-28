# วิธีเพิ่ม widget

widget ทุกตัวอยู่ในแอปและเราตรวจโค้ดเอง (ไม่มีการติดตั้ง widget จากภายนอก ดูเหตุผลใน [design/custom-widgets.md](design/custom-widgets.md)) widget หนึ่งตัวคือโฟลเดอร์เดียวใน `ui/widgets/<id>/` ส่วนตัวอย่างในหน้าตั้งค่าใช้โค้ดเดียวกับของจริง

## 1. หน้าตา: `ui/widgets/<id>/`

`widget.js` ลงทะเบียน widget (รายละเอียดทุกช่องอยู่ที่หัวไฟล์ `ui/widgets/api.js`):

```js
SuperNotch.widget({
  id: "countdown",
  icon: "timer",                 // ชื่อไอคอนใน ui/shared/icons.js
  className: "card countdown",
  maxSlots: 2,                   // มีหน้าตาให้กว้างสุดกี่ช่อง (ไม่ใส่ = เต็มหน้า)
  repeatable: true,              // วางซ้ำได้ แต่ละตัวมีค่าตั้งของตัวเอง
  settings: [{ key: "place", type: "place" }],   // ช่องในแผง ⚙ (place, timezones, apps, select)
                                 // ใส่ minSlots: 2 ถ้าช่องนั้นมีผลเฉพาะตอนกว้างตั้งแต่ 2 ช่อง
  uses: ["countdown"],           // ข้อมูลสดที่ใช้ (คีย์ของ ctx.data) เปลี่ยนเมื่อไรวาดใหม่

  // ข้อมูลตัวอย่างสำหรับหน้าตั้งค่า หน้าตาเหมือน ctx.data
  sample: () => ({ countdown: { days: 12, title: "Trip" } }),

  render(el, ctx) {
    const c = ctx.data.countdown;
    el.innerHTML = ctx.size === "s"
      ? `<div class="title">${c.days}</div>`
      : `<div class="title">${esc(c.title)}</div><div class="sub">${c.days}</div>`;
  },
});
```

- `ctx.size` เป็น `"s"` / `"m"` / `"l"` (1, 2, 3 ช่องขึ้นไป) ทำหน้าตาให้ครบทุกขนาดที่อนุญาต
- `widget.css` ใช้ class ของ widget นำหน้าทุกกฎ (เช่น `.countdown .title`) สีและชิ้นส่วนกลางอยู่ใน `ui/widgets/theme.css`
- ปุ่มต่าง ๆ ผูก event ใน `render` ได้เลย ในหน้าตั้งค่ากดไม่ได้อยู่แล้ว

## 2. เพิ่มลงหน้าต่าง

- `ui/notch/index.html`: เพิ่ม `<link>` ของ `widget.css` และ `<script>` ของ `widget.js`
- `ui/settings/index.html`: เพิ่ม `<script>` ของ `widget.js`
- `ui/settings/js/model.js`: เพิ่ม id ใน `WIDGET_ORDER` (ลำดับในเมนู "เพิ่ม widget")
- `ui/shared/i18n.js`: เพิ่ม `widget_<id>` และข้อความอื่นทั้งภาษาอังกฤษและไทย

## 3. ฝั่ง Rust: `crates/core/src/config.rs`

- เพิ่มชื่อใน `enum Widget`
- **ต้องตรงกับ `widget.js`:** `max_slots`, `default_slots` และ `repeatable` (Rust ใช้ตรวจไฟล์ตั้งค่า ส่วน JS ใช้วาดหน้าตั้งค่า ถ้าไม่ตรงกัน ตั้งค่าจะให้เลือกขนาดที่ Rust ตัดทิ้ง)

## 4. ถ้า widget ต้องใช้ข้อมูลจากเครื่อง

- เขียนโมดูลใน `src-tauri/src/widgets/<id>.rs` (เพิ่มใน `widgets/mod.rs`)
  - ส่งข้อมูลเป็น event ไปที่หน้าต่าง notch (`app.emit_to(NOTCH_WINDOW, ...)`) หรือเป็น command ใน `src-tauri/src/commands.rs`
  - ดึงหรือเปิดเครื่องมือเฉพาะตอนที่มี widget อยู่บนหน้า (`config.has_widget(...)`) และถ้าทำได้ เฉพาะตอนหน้านั้นเปิดอยู่
- ฝั่ง notch:
  - เพิ่มคีย์ใน `DATA` (`ui/notch/js/state.js`)
  - รับ event แล้วเรียก `drawWidgets("<คีย์>")` ใน `ui/notch/js/main.js` หรือดึงตอนเปิดหน้าใน `refreshShown()` (`ui/notch/js/live.js`)
- ถ้าต้องขอสิทธิ์ใหม่ (เช่น กล้อง) เพิ่มคำอธิบายใน `src-tauri/Info.plist` และในตารางสิทธิ์ของ README

## 5. ตรวจ

- `cargo test` และ `cargo build` ต้องไม่มี warning
- ดูทุกขนาดทั้งใน notch และในหน้าตั้งค่า ทั้งภาษาไทยและอังกฤษ
- build แอปด้วย `scripts/build.sh` แล้วลองในแอปจริง
