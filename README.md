# m&mac — پاک‌کنندهٔ دیسک شفاف و فوق‌امن برای macOS

<p align="center">
  <img src="src-tauri/icons/icon.png" width="128" alt="m&mac icon" />
</p>

<p align="center">
  <strong>m&mac</strong> — یک برنامهٔ پاک‌سازی دیسک برای macOS که همه‌چیز را شفاف نشان می‌دهد،
  هرگز حذف دائمی نمی‌کند و هر مسیر را دقیقاً قبل از انتقال به Trash دوباره اعتبارسنجی می‌کند.
</p>

<p align="center">
  <img src="screenshots/app-light-fa.png" alt="m&mac — light theme (Persian)" width="820" />
</p>
<p align="center">
  <img src="screenshots/app-dark-en.png" alt="m&mac — dark theme (English)" width="820" />
  <br />
  <sub>نگارش‌های روشن (شیشهٔ یخی) و تیره (زمردی-مشکی) — نمونهٔ رابط کاربری با داده‌های آزمایشی</sub>
</p>

---

## فارسی

### m&mac چه می‌کند؟

- **اسکن هوشمند کش‌ها:** کش مرورگرهای Edge، Firefox، Chrome و Safari (فقط پوشه‌های کش مجاز).
  اگر مرورگری باز باشد، کش‌هایش برای ایمنی **رد** می‌شوند و پیام روشن نمایش داده می‌شود.
  هرگز به `Login Data`، `Cookies`، `Bookmarks`، `History`، `places.sqlite`، `key4.db`،
  `logins.json` یا `IndexedDB` دست نمی‌زند.
- **باقی‌مونده‌ها («بررسی کن»):** پوشه‌های بی‌صاحب در `~/Library/Application Support` و
  `~/Library/Caches` با بررسی `/Applications`، `~/Applications`،
  `LaunchAgents`/`LaunchDaemons` و برنامه‌های در حال اجرا پیدا می‌شوند.
  همه به‌صورت **پیش‌فرض انتخاب‌نشده** و با توضیح ساده (Edge، Firefox، Mist، Topaz،
  Softdeluxe/FDM، Movist Pro و …) نمایش داده می‌شوند.
- **فایل‌های تکراری:** یک پوشه (مثلاً `~/Downloads`) انتخاب می‌کنید و مقایسه در چهار مرحله
  انجام می‌شود: **اندازه → BLAKE3 جزئی → BLAKE3 کامل → مقایسهٔ بایت‌به‌بایت**.
  لینک‌های سخت (`st_nlink > 1`)، فایل‌های iCloud دانلودنشده (`SF_DATALESS`)، فایل‌های قفل
  (`uchg`/`schg`) و بسته‌های اتمی نادیده گرفته می‌شوند. **حداقل یک نسخهٔ انتخاب‌نشده از هر گروه**
  همیشه باقی می‌ماند (هم در رابط کاربری و هم در هستهٔ Rust اعمال می‌شود).
- **موارد محافظت‌شده:**
  - `/Users/Shared/Previously Relocated Items*` فقط در Finder نمایش داده می‌شود.
  - `~/Parallels` و فایل‌های `*.pvm` فقط راهنمای آزادسازی فضا هستند
    (`Shut Down → Reclaim Space`) و هرگز حذف نمی‌شوند.
  - `/Users/Shared/Mist/Cache` فقط با انتخاب دستی (پیش‌فرض خاموش) و پس از اعتبارسنجی
    مالکیت/محتوا قابل انتخاب است.
- **نمایش واقعی دیسک:** فضای آزاد/کل با `statfs` و خلاصهٔ اسنپ‌شات‌های محلی Time Machine
  به‌صورت فقط‌خواندنی از `tmutil listlocalsnapshots /`.
- **ژورنال بازیابی:** هر مورد منتقل‌شده با مسیر اصلی و مسیر Trash در
  `~/Library/Application Support/m-and-mac/journal.json` ثبت می‌شود.
- **دو زبانه و آفلاین:** `FA | EN` (پیش‌فرض انگلیسی LTR؛ با دکمهٔ FA فارسی RTL می‌شود؛ پارامتر `?lang=fa` یا `?lang=en` هم پشتیبانی می‌شود)، تم روشن و تیره، بدون هیچ CDN یا
  تله‌متری؛ تمام منابع (از جمله قلم رابط کاربری) داخل برنامه جای گرفته‌اند.

### تضمین‌های ایمنی

1. **هیچ حذف دائمی‌ای وجود ندارد:** نه `rm -rf`، نه `sudo`، نه `mv ~/.Trash`. انتقال به Trash
   فقط از طریق API بومی macOS انجام می‌شود:
   `NSFileManager.trashItemAtURL:resultingItemURL:error:` (با حفظ «Put Back» در Finder).
2. **اعتبارسنجی مجدد قبل از هر انتقال (ضد TOCTOU):** `symlink_metadata` (هرگز دنبال سیم‌لینک
   نمی‌رود)، تطبیق `(st_dev, st_ino)` با زمان اسکن، بررسی نوع مسیر و پرچم‌های قفل
   `uchg`/`schg`; اگر چیزی تغییر کرده باشد، مورد رد می‌شود (fail closed).
3. **Allowlist سخت‌گیرانه:** فقط پوشه‌های کش مجاز مرورگرها (`Cache`، `Code Cache`،
   `GPUCache`، `cache2` و کش اختصاصی Safari) و باقی‌مانده‌ها/تکراری‌های تأییدشده قابل انتقال‌اند.
4. **کنترل مرورگر باز:** Edge (`com.microsoft.edgemac`)، Firefox (`org.mozilla.firefox`)،
   Chrome (`com.google.Chrome`) و Safari (`com.apple.Safari`) با `NSWorkspace` بررسی می‌شوند؛
   اگر باز باشند، کش‌هایشان رد می‌شود.
5. **بسته‌های اتمی:** هرگز داخل `.app`، `.photoslibrary`، `.fcpbundle`، `.vmbundle`،
   `.pvm`، `.pvmp`، `.hdd`، `.hds`، `.macvm` و `.vmwarevm` وارد نمی‌شود.
6. **هستهٔ Rust صاحب همه‌چیز است:** رابط کاربری فقط شناسه‌های مبهم (`candidate_id`) و
   `plan_id` کوتاه‌عمر (۲۰ دقیقه، یک‌بارمصرف) می‌گیرد؛ هیچ دستور عمومی
   `delete(path)` یا `trash(path)` در دسترس WebView نیست.
7. **یک منبع حقیقت برای «کپی دستور» و «اجرا»:** پیش‌نمایش، دستور ایمن و غیرمخرب
   `ls -ld '…' '…'` می‌سازد (با نقل‌قول تک‌نقل‌قولی امن POSIX؛ کاراکترهای کنترلی و مسیرهای
   غیر UTF-8 رد می‌شوند). تست واحد `copy_matches_run` ثابت می‌کند مسیرهای دستور نمایش‌داده‌شده
   دقیقاً همان مسیرهای اجراشده‌اند — همان مجموعه و همان ترتیب. هرگز `rm -rf` تولید نمی‌شود.
8. **CSP سخت‌گیرانه و DOM ایمن:** تمام نام فایل‌ها، مسیرها و خروجی ترمینال با
   `textContent`/سازنده‌های امن DOM رندر می‌شوند؛ `innerHTML` اصلاً استفاده نمی‌شود.
9. **Trash ≠ آزادسازی فضا:** برنامه صادقانه می‌گوید که انتقال به Trash فضا را فوراً آزاد
   نمی‌کند و برای آزادسازی نهایی دکمهٔ جداگانهٔ **خالی‌کردن Trash** با تأیید صریح وجود دارد
   (که آن هم از Finder استفاده می‌کند).

### نصب

1. از بخش [Releases](../../releases) فایل `.dmg` مربوط به Apple Silicon را دانلود کنید.
2. فایل `.dmg` را باز کنید و **m&mac** را به پوشهٔ **Applications** بکشید.
3. اول این دو راه را امتحان کنید: روی آیکون **m&mac** در Applications **راست‌کلیک (یا Control-کلیک) → Open** را بزنید و در پنجرهٔ هشدار دوباره **Open** را تأیید کنید؛ یا به **System Settings → Privacy & Security** بروید و روی **Open Anyway** کلیک کنید.
4. اگر macOS پیام **«m&mac is damaged and can't be opened»** را نشان داد (دکمهٔ **Open Anyway** ظاهر نمی‌شود؛ این حالت روی Apple Silicon یا وقتی فایل با دانلود منیجر دانلود شده شایع است)، در Terminal این دستور را **فقط برای همین برنامه** اجرا کنید:

   ```bash
   xattr -cr '/Applications/m&mac.app' && open '/Applications/m&mac.app'
   ```

   این دستور فقط تگ قرنطینه را از خود `m&mac.app` برمی‌دارد تا مسیر عادی اولین اجرا باز شود؛ آن را روی برنامه‌های دیگر اجرا نکنید.

> **مهم — Gatekeeper (نسخهٔ بدون امضای تجاری):**
> `"signingIdentity": "-"` در این بیلد فقط امضای **ad-hoc** (محلی) است؛ این نسخه با **Developer ID** اپل امضا نشده و **notarize** هم نشده است. بنابراین macOS در اولین اجرا ممکن است هشدار امنیتی نشان دهد، یا اگر تگ قرنطینهٔ دانلود روی فایل مانده باشد پیام `is damaged` بدهد و دکمهٔ **Open Anyway** ظاهر نشود؛ در آن صورت راه‌حل همان مرحلهٔ ۴ است. برای انتشار عمومی آینده، امضا با Developer ID + Hardened Runtime + notarization توصیه می‌شود.

### یادداشت‌های macOS و دسترسی‌ها

- **Empty Trash:** خالی‌کردن Trash از طریق اسکریپت بومی Finder انجام می‌شود؛ macOS ممکن است
  بار اول اجازهٔ کنترل Finder را بپرسد. اگر رد کنید، کافی است روی آیکون Trash در Dock
  راست‌کلیک کرده و **Empty Trash** را بزنید.
- **Full Disk Access:** اجباری نیست. برخی کش‌ها ممکن است بدون دسترسی قابل خواندن نباشند؛
  برنامه آن‌ها را با پیام روشن رد می‌کند و هرگز `sudo` نمی‌زند.
- **اسنپ‌شات‌های Time Machine:** فقط‌خواندنی گزارش می‌شوند و هرگز حذف نمی‌شوند؛ ممکن است تا
  حذف آن‌ها فضای آزادشده به‌طور کامل قابل استفاده نباشد.
- این برنامه فقط برای macOS 11+ ساخته شده و در این مخزن نسخهٔ ویندوز/لینوکس ندارد.

### ساخت از سورس

پیش‌نیازها: macOS (برای بیلد نهایی)، Rust stable، Node.js 20.

```bash
# ۱) تست‌های واحد هستهٔ ایمنی و لایهٔ Tauri
cargo test --workspace

# ۲) نصب Tauri CLI
npm install

# ۳) ساخت نسخهٔ Apple Silicon (.dmg + .app)
npx tauri build --target aarch64-apple-darwin
```

خروجی در `target/aarch64-apple-darwin/release/bundle/dmg/` ساخته می‌شود. گردش‌کار
`.github/workflows/release.yml` همین مراحل را روی `macos-15` اجرا می‌کند، تست‌ها را اجرا
می‌کند و `.dmg` را به Release با تگ `v*` (مثلاً `v1.0.0`) پیوست می‌کند.

### ساختار پروژه

```
mmac-core/            هستهٔ ایمنی خالص Rust (بدون وابستگی به Tauri؛ قابل تست روی هر پلتفرم)
  ├─ quoting.rs       نقل‌قول امن POSIX (shq) + اعتبارسنجی مسیر
  ├─ paths.rs         allowlist مرورگرها، بسته‌های اتمی، مسیرهای محافظت‌شده، APFS NFC/حروف‌کوچک
  ├─ scanner.rs       اسکن کش‌ها، باقی‌مانده‌ها (بررسی نصب/اجرا)، موارد محافظت‌شده
  ├─ duplicates.rs    اندازه → BLAKE3 جزئی → BLAKE3 کامل → بایت‌به‌بایت + نگهداشتن یک نسخه
  ├─ session.rs       plan_id منقضی‌شونده/یک‌بارمصرف، پیش‌نمایش، اعتبارسنجی، اجرا، ژورنال
  ├─ trash.rs         NSFileManager.trashItemAtURL + ژورنال بازیابی + Empty Trash از Finder
  ├─ disk.rs          statfs + خلاصهٔ خواندنی tmutil
  └─ meta.rs          symlink_metadata، اندازه‌گیری بدون دنبال‌کردن سیم‌لینک
src-tauri/            لایهٔ دستورهای Tauri v2 (اینجنکشن فقط از Rust به WebView)
src/                  رابط کاربری vanilla HTML/CSS/JS (بدون فریم‌ورک، بدون CDN، آفلاین کامل)
.github/workflows/    گردش‌کار انتشار macOS dmg
scripts/make_icon.py  تولید آیکون‌های PNG/ICNS/ICO به‌صورت برنامه‌نویسی‌شده
```

دستورهای Tauri: `scan_mac`، `pick_folder`، `scan_duplicates`، `get_plan_preview`،
`execute_plan`، `reveal_in_finder`، `empty_trash_confirmed`، `get_disk_info`، `get_app_info`.

---

## English

### What m&mac does

- **Smart cache scan:** browser caches for Edge, Firefox, Chrome and Safari (allowlisted cache
  leaves only). If a browser is running, its caches are **skipped** with a clear notice.
  `Login Data`, `Cookies`, `Bookmarks`, `History`, `places.sqlite`, `key4.db`, `logins.json`
  and `IndexedDB` are never touched.
- **Possible leftovers (“Review”):** orphaned folders in `~/Library/Application Support` and
  `~/Library/Caches` are cross-checked against `/Applications`, `~/Applications`,
  `LaunchAgents`/`LaunchDaemons` and running apps. They are **unchecked by default** and come
  with plain explanations (Edge, Firefox, Mist, Topaz, Softdeluxe/FDM, Movist Pro, …).
- **Duplicate finder:** pick a folder (e.g. `~/Downloads`) and files are matched in four
  stages: **Size → Partial BLAKE3 → Full BLAKE3 → Byte-for-byte compare**. Hardlinks
  (`st_nlink > 1`), iCloud dataless stubs (`SF_DATALESS`), locked files (`uchg`/`schg`) and
  atomic bundles are skipped. **At least one unselected survivor per group** is always
  enforced (both in the UI and in the Rust engine).
- **Protected items:**
  - `/Users/Shared/Previously Relocated Items*` — review in Finder only.
  - `~/Parallels` and `*.pvm` files — guidance only (`Shut Down → Reclaim Space`); never
    deleted.
  - `/Users/Shared/Mist/Cache` — manual opt-in only (off by default), validated for ownership
    and contents before it can be selected.
- **Real disk info:** `statfs` free/total space plus a read-only Time Machine local snapshot
  summary from `tmutil listlocalsnapshots /`.
- **Recovery journal:** every moved item is recorded (original path → Trash path) in
  `~/Library/Application Support/m-and-mac/journal.json`.
- **Bilingual & offline:** `FA | EN` (English LTR by default; the FA button switches to Persian RTL; `?lang=fa` / `?lang=en` URL parameter supported), light and dark themes, zero
  CDN, zero telemetry. All assets, including the UI typeface, are embedded in the app.

### Safety guarantees

1. **No permanent deletion:** no `rm -rf`, no `sudo`, no `mv ~/.Trash`. Items are moved with
   the native macOS Trash API: `NSFileManager.trashItemAtURL:resultingItemURL:error:` (keeps
   Finder’s “Put Back” behavior and collision handling).
2. **Revalidation before every move (TOCTOU-safe):** `symlink_metadata` (never follows
   symlinks), `(st_dev, st_ino)` match against the scan snapshot, type check, and
   `uchg`/`schg` immutable-flag check; anything changed is skipped (fail closed).
3. **Strict allowlists:** only allowlisted browser cache leaves (`Cache`, `Code Cache`,
   `GPUCache`, `cache2`, Safari’s dedicated cache folder), verified leftovers, and verified
   duplicates may be moved.
4. **Running-browser check:** Edge (`com.microsoft.edgemac`), Firefox
   (`org.mozilla.firefox`), Chrome (`com.google.Chrome`) and Safari (`com.apple.Safari`) are
   checked via `NSWorkspace`; open browsers’ caches are skipped.
5. **Atomic bundles:** never descends into `.app`, `.photoslibrary`, `.fcpbundle`,
   `.vmbundle`, `.pvm`, `.pvmp`, `.hdd`, `.hds`, `.macvm`, `.vmwarevm`.
6. **Rust owns everything:** the WebView only receives opaque `candidate_id`s and a
   short-lived, single-use `plan_id` (20 minutes). There is no generic `delete(path)` or
   `trash(path)` command exposed to JavaScript.
7. **Single source of truth for copy vs. run:** the preview emits a safe, non-destructive
   dry-run command `ls -ld '…' '…'` with POSIX single-quoting (`'` → `'\''`; control chars
   and non-UTF-8 paths are rejected). The `copy_matches_run` unit test proves the emitted
   command paths equal the executed paths — same set, same order. `rm -rf` is never emitted.
8. **Strict CSP & safe DOM:** every filename, path and terminal output is rendered via
   `textContent` / safe DOM builders; `innerHTML` is never used.
9. **Trash ≠ freed space:** the app honestly reports that moving to Trash does not free disk
   space yet, and a separate, explicitly confirmed **Empty Trash** action (performed via
   Finder) is provided for final reclamation.

### Installation

1. Download the Apple Silicon `.dmg` from [Releases](../../releases).
2. Open the `.dmg` and drag **m&mac** into **Applications**.
3. First try these: right-click (or Control-click) **m&mac** in Applications → **Open** and confirm **Open** in the warning dialog; or go to **System Settings → Privacy & Security** and click **Open Anyway**.
4. If macOS shows **“m&mac is damaged and can't be opened”** (no **Open Anyway** button appears; this is common on Apple Silicon or when the file was downloaded with a download manager), run this command in Terminal **only for this app**:

   ```bash
   xattr -cr '/Applications/m&mac.app' && open '/Applications/m&mac.app'
   ```

   It removes the quarantine attribute from `m&mac.app` only so the normal first-launch flow can proceed; do not run it on other apps.

> **Important — Gatekeeper (unsigned build):**
> `"signingIdentity": "-"` in this build is only **ad-hoc** (local) signing; it is not signed with an Apple **Developer ID** and is not **notarized**. On first launch macOS may therefore show a security warning, or show `is damaged` with no **Open Anyway** button when the download quarantine flag is still on the file; in that case use step 4. For future public distribution, Developer ID signing + Hardened Runtime + notarization is recommended.

### macOS permission notes

- **Empty Trash:** performed through a native Finder script; macOS may ask for permission to
  control Finder the first time. If denied, simply right-click the Trash icon in the Dock and
  choose **Empty Trash**.
- **Full Disk Access:** not required. Some caches may be unreadable without it; m&mac skips
  them with a clear notice and never uses `sudo`.
- **Time Machine snapshots:** reported read-only and never deleted; freed space may not be
  fully usable until snapshots are removed by you.
- macOS 11+ only; this repository does not include a Windows/Linux build.

### Build from source

Requirements: macOS (for the final bundle), Rust stable, Node.js 20.

```bash
# 1) Unit tests for the safety engine and the Tauri layer
cargo test --workspace

# 2) Install the Tauri CLI
npm install

# 3) Build the Apple Silicon app + dmg
npx tauri build --target aarch64-apple-darwin
```

The bundle is written to `target/aarch64-apple-darwin/release/bundle/dmg/`. The
`.github/workflows/release.yml` workflow runs these steps on `macos-15`, runs the unit tests,
and attaches the `.dmg` to a GitHub Release for any `v*` tag (e.g. `v1.0.0`).

### Project layout

```
mmac-core/            Pure-Rust safety engine (no Tauri dependency; tests run anywhere)
  ├─ quoting.rs       safe POSIX single-quoting (shq) + path validation
  ├─ paths.rs         browser allowlists, atomic bundles, protected paths, APFS NFC/case keys
  ├─ scanner.rs       caches, leftovers (installed/running-app cross-check), protected items
  ├─ duplicates.rs    size → partial BLAKE3 → full BLAKE3 → byte compare + survivor rule
  ├─ session.rs       expiring single-use plan_id, preview, validation, execution, journal
  ├─ trash.rs         NSFileManager.trashItemAtURL + recovery journal + Finder Empty Trash
  ├─ disk.rs          statfs + read-only tmutil snapshot summary
  └─ meta.rs          symlink_metadata helpers and symlink-safe size calculation
src-tauri/            Tauri v2 command layer (injection only from Rust to the WebView)
src/                  Vanilla HTML/CSS/JS UI (no framework, no CDN, fully offline)
.github/workflows/    macOS dmg release workflow
scripts/make_icon.py  programmatic PNG/ICNS/ICO icon generator
```

Tauri commands: `scan_mac`, `pick_folder`, `scan_duplicates`, `get_plan_preview`,
`execute_plan`, `reveal_in_finder`, `empty_trash_confirmed`, `get_disk_info`, `get_app_info`.

---

## License

[MIT](LICENSE) © 2026 Mori
