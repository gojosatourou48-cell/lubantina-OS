# حزمة بناء نظام Lubantino OS (لوبانتينو أو إس)

هذه الحزمة تحتوي على كل ما تحتاجه لبناء توزيعة **Lubantino OS** المبنية على **Ubuntu / Lubuntu** مع الحفاظ على النظام الأصلي كما هو وتغيير الأشياء التي طلبتها فقط:

- **تغيير الاسم في كل مكان إلى `Lubantino OS`** (`/etc/os-release`، `/etc/lsb-release`، `/etc/issue`، قائمة `GRUB`).
- **الخلفية الجديدة (`assets/lubantino-wallpaper.jpg`)** كخلفية افتراضية لسطح المكتب وشاشة الدخول.
- **صوت إقلاع لطيف وهادئ (`assets/lubantino-startup.wav`)** يعمل تلقائياً عند تسجيل الدخول.
- **تثبيت البرامج المطلوبة:**
  - Wine + Winetricks
  - VLC
  - Flameshot
  - OBS Studio
  - Visual Studio Code (من مستودع Microsoft الرسمي)
- **إدماج مشروع Taria الخاص بك** داخل `/opt/taria` (مع أمر `taria-info` للوصول السريع).

> **ملاحظة مهمة حول Visual Studio:** برنامج Microsoft Visual Studio (الكامل) مخصّص لنظام Windows فقط ولا تتوفر منه نسخة رسمية لنظام Linux. لذلك تم تضمين **VS Code** رسمياً، ويمكنك أيضاً تفعيل تثبيت `.NET SDK` من داخل السكربت إذا كنت تبرمج بلغة C#.

## طريقة الاستخدام

### الخيار 1: بناء ملف ISO قابل للإقلاع (على جهاز أو بيئة Ubuntu/Lubuntu)
1. فك ضغط هذه الحزمة وحمّل ملف `ubuntu-*.iso` أو `lubuntu-*.iso` الرسمي.
2. شغّل الأمر التالي داخل مجلد الحزمة:
   ```bash
   sudo bash scripts/build-lubantino-iso.sh /path/to/ubuntu-or-lubuntu.iso
   ```
3. سينتج لك ملف **`lubantino-os.iso`** جاهز للحرق على فلاشة أو التشغيل على VirtualBox.

### الخيار 2: تطبيق التعديلات مباشرة على نظام Ubuntu/Lubuntu مثبّت حالياً
```bash
sudo bash scripts/customize-lubantino.sh
```
