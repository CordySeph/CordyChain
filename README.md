# Crypto Project (Privacy-Focused)

โปรเจกต์นี้เป็นการพัฒนาบล็อกเชนขนาดเล็กเพื่อการศึกษา โดยเน้นฟีเจอร์ด้านความเป็นส่วนตัวและความปลอดภัย

## ฟีเจอร์หลัก
1.  **Blockchain Core:** ระบบบล็อกที่มีการเชื่อมต่อและทำ Hashing (SHA-256)
2.  **Wallet System:** รองรับการสร้างคีย์คู่ (Public/Private Key) ด้วย ECDSA (secp256k1)
3.  **Consensus:** กลไก Proof-of-Work (PoW) ง่ายๆ เพื่อการทำเหมือง (Mining)
4.  **P2P Networking:** รองรับการสื่อสารข้อมูลบล็อกระหว่างโหนดผ่าน TCP
5.  **Privacy (Stealth Addresses):** ปกปิดผู้รับในธุรกรรม
6.  **Confidential Transactions:** รองรับการเปรียบเทียบระหว่าง:
    *   **Transparent Transaction:** แสดงจำนวนเงินตรงๆ (เพื่อความโปร่งใส)
    *   **Confidential Transaction:** ใช้ Pedersen Commitment เพื่อปกปิดจำนวนเงิน (เพื่อความเป็นส่วนตัว)

## วิธีการใช้งาน

### 1. การเตรียมการ
ตรวจสอบว่าติดตั้ง Rust/Cargo แล้ว

### 2. การรันโหนด (P2P Networking)

เปิด Terminal 2 หน้า:

**Terminal 1 (Server):**
```bash
cd crypto-project
cargo run
```
*โหนดจะเปิด Port 8080 และรอรับข้อมูล*

**Terminal 2 (Client):**
```bash
cd crypto-project
cargo run -- client
```
*โหนดจะสร้างธุรกรรมและส่งข้อมูลบล็อกไปยัง Server*

### 3. การเปรียบเทียบประเภทธุรกรรม
ใน `src/main.rs` คุณสามารถรันโปรแกรมเพื่อดูความแตกต่างระหว่าง:
*   `Transparent Transaction` (แสดงยอดเงินชัดเจน)
*   `Confidential Transaction` (แสดงเป็น Commitment ที่ปิดบังข้อมูล)

---
*หมายเหตุ: โปรเจกต์นี้มีไว้เพื่อการศึกษาเท่านั้น ห้ามใช้จัดการทรัพย์สินจริง*
