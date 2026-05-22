# Roadmap: การพัฒนาคริปโตเคอร์เรนซีเพื่อการศึกษา (Rust)

เป้าหมายของโปรเจกต์นี้คือการสร้าง Blockchain พื้นฐานด้วยภาษา Rust เพื่อให้เข้าใจหลักการทำงานของคริปโตเคอร์เรนซีอย่างลึกซึ้ง โดยเน้นที่ความปลอดภัย ความเร็ว และความเป็นส่วนตัว

## ระยะที่ 1: พื้นฐานโครงสร้าง (The Core)
- [ ] สร้างโครงสร้างข้อมูล Block และ Blockchain
- [ ] Implement ระบบ Hashing (ใช้ SHA-256)
- [ ] สร้างระบบจัดการบัญชี (Wallets) ด้วย ECDSA (Elliptic Curve Digital Signature Algorithm)
- [ ] สร้างระบบ Transaction พื้นฐาน (Input/Output)

## ระยะที่ 2: ระบบเครือข่ายและการยอมรับร่วม (Networking & Consensus)
- [ ] พัฒนา Peer-to-Peer (P2P) networking (ใช้ไลบรารีอย่าง `libp2p`)
- [ ] Implement กลไกการตกลงร่วมกัน (Consensus Mechanism) แบบเรียบง่าย เช่น Proof of Work (PoW)

## ระยะที่ 3: ความเป็นส่วนตัวและความเร็ว (Privacy & Performance)
- [ ] ศึกษาและนำเทคนิค Stealth Addresses มาประยุกต์ใช้เพื่อปกปิดปลายทาง
- [ ] ศึกษาการใช้ Zero-Knowledge Proofs (ZKPs) พื้นฐาน เพื่อปกปิดยอดเงิน
- [ ] ปรับปรุง Performance (เช่น การใช้ Concurrent processing ใน Rust)

## หลักการสำคัญ
- **Don't roll your own crypto:** ใช้ Library มาตรฐานที่ผ่านการตรวจสอบเสมอ
- **Security First:** เน้นการเขียนโค้ดที่ปลอดภัย (Memory Safety)
- **Incremental Development:** ทำทีละส่วนให้ทำงานได้ก่อน แล้วค่อยเพิ่มความซับซ้อน

---
*หมายเหตุ: โปรเจกต์นี้มีไว้เพื่อการศึกษาเท่านั้น ห้ามใช้จัดการทรัพย์สินจริง*
