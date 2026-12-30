'use strict';

/* ==========================================================================
   m&mac — frontend (vanilla JS, zero dependencies, 100% offline)
   Every filename, path and command is rendered with textContent / safe DOM
   builders. innerHTML is never used. The backend owns all filesystem access.
   ========================================================================== */

const SVG_NS = 'http://www.w3.org/2000/svg';

const ICON_PATHS = {
  layers: ['M4 7.2 12 3l8 4.2-8 4.2z','M4 12l8 4.2 8-4.2','M4 16.8 12 21l8-4.2'],
  copy: ['M9 9h10v10H9z', 'M5 15V5h10'],
  check: ['M5 12.5l4.4 4.4L19 7.3'],
  hand: [
    'M8 12V5.2a1.4 1.4 0 012.8 0V11',
    'M10.8 11V4.6a1.4 1.4 0 012.8 0V11',
    'M13.6 11V6a1.4 1.4 0 012.8 0v8.2c0 3.2-2.2 5.8-5.4 5.8h-.8c-3 0-5.2-2.2-5.6-5.2l-.6-4.4a1.4 1.4 0 012.7-.6',
  ],
  play: ['M7.5 5.2l11 6.8-11 6.8z'],
  lock: ['M6.5 11h11v9h-11z', 'M9.2 11V8.2a2.8 2.8 0 015.6 0V11'],
  chevron: ['M6 9l6 6 6-6'],
  trash: ['M4 7h16', 'M9.2 7V4.2h5.6V7', 'M6.8 7l.9 12.8h8.6L17.2 7'],
  folder: ['M3.5 7.5a2 2 0 012-2h4.2l2 2.1h6.8a2 2 0 012 2v7.9a2 2 0 01-2 2h-13a2 2 0 01-2-2z'],
  shield: ['M12 3.2L19.5 6v6c0 4.6-3.2 7.6-7.5 8.8C7.7 19.6 4.5 16.6 4.5 12V6z', 'M9 12.2l2.2 2.2 4-4.4'],
  reveal: ['M14 4h6v6', 'M20 4l-9 9', 'M11 6H5v13h13v-6'],
  refresh: ['M20 12a8 8 0 10-2.3 5.7', 'M20 5v5h-5'],
  warning: ['M12 3.5l9.5 17h-19z', 'M12 9.5v5', 'M12 17.6v.4'],
  info: ['M12 3.5a8.5 8.5 0 100 17 8.5 8.5 0 000-17z', 'M12 11v5.5', 'M12 7.8v.4'],
  duplicate: ['M8.5 8.5h11v11h-11z', 'M15.5 8.5V5.7a1.2 1.2 0 00-1.2-1.2H5.7a1.2 1.2 0 00-1.2 1.2v8.6a1.2 1.2 0 001.2 1.2H8.5'],
  sparkles: ['M12 3l1.9 4.9L18.8 9.8l-4.9 1.9L12 16.6l-1.9-4.9L5.2 9.8l4.9-1.9z', 'M18.5 15.2l.8 2.1 2.1.8-2.1.8-.8 2.1-.8-2.1-2.1-.8 2.1-.8z'],
  folderOpen: ['M3.5 7.5a2 2 0 012-2h4.2l2 2.1h6.8a2 2 0 012 2v1.4', 'M3.8 19.5l2-7.5h15l-2 7.5z'],
  clock: ['M12 3.5a8.5 8.5 0 100 17 8.5 8.5 0 000-17z', 'M12 7.5V12l3 2'],
};

/* ------------------------------- Strings ---------------------------------- */
const STR = {
  fa: {
    'rail.smart': 'اسکن هوشمند',
    'rail.caches': 'فایل‌های موقتی (Cache)',
    'rail.leftovers': 'باقی‌مونده‌ها',
    'rail.duplicates': 'تکراری‌ها',
    'rail.protected': 'محافظت‌شده',
    'tab.caches': 'فایل‌های موقتی (Cache)',
    'tab.leftovers': 'نصاب‌ها و باقی‌مونده‌ها',
    'tab.duplicates': 'تکراری‌ها',
    'orb.caption': 'فضای آزادشدنی امن',
    'disk.freeOf': 'آزاد از',
    'footer.safeNote': 'ارسال امن به Trash — کاملاً قابل بازگشت',
    'footer.emptyTrash': 'خالی‌کردن Trash…',
    'footer.cleanAll': 'پاک‌سازی با یک کلیک ({size})',
    'theme.toggle': 'تغییر تم',
    'theme.toDark': 'رفتن به تم تیره',
    'theme.toLight': 'رفتن به تم روشن',
    'scan.statusScanning': 'در حال اسکن ایمن…',
    'scan.statusReady': 'اسکن کامل شد',
    'scan.statusWaiting': 'آمادهٔ اسکن',
    'scan.promptTitle': 'اول اسکن کنیم',
    'scan.promptDesc': 'هنوز چیزی انتخاب نشده است. اسکن را شروع کنید تا برنامه ببیند چه چیزی واقعاً لازم است انجام شود؛ بعد خودتان انتخاب می‌کنید.',
    'scan.start': 'شروع اسکن',
    'scan.tileTemp': 'فایل‌های موقتی (Cache)',
    'scan.tileLeft': 'نصاب‌ها و باقی‌مونده‌ها',
    'scan.tileDup': 'تکراری‌ها',
    'scan.tileHint': 'بعد از اسکن، حجم هرکدام اینجا زنده معلوم می‌شود',
    'scan.statusError': 'اسکن ناموفق بود',
    'scan.rescan': 'اسکن دوباره',
    'badge.safe': 'امن',
    'badge.review': 'بررسی کن',
    'badge.reminder': 'راهنما',
    'badge.protected': 'محافظت‌شده',
    'badge.survivor': 'نگه‌داشته‌شده',
    'card.safePreview': 'پیش‌نمایش ایمن',
    'card.copyCommand': 'کپی دستور',
    'card.copied': 'کپی شد',
    'card.manual': 'خودم دستی می‌کنم',
    'card.run': 'برنامه انجام بده',
    'card.running': 'در حال انتقال…',
    'card.done': 'انجام شد',
    'card.ready': 'آماده — {size} (Trash — قابل بازگشت)',
    'card.noSelection': 'هیچ موردی از این کارت انتخاب نشده',
    'card.loadingPreview': 'در حال بررسی مسیرها…',
    'card.kept': 'نگه داشته می‌شود',
    'card.keepLabel': 'این مورد محافظت‌شده است',
    'card.memberSelect': 'انتخاب این مورد',
    'card.groupSelect': 'انتخاب همهٔ موارد این کارت',
    'card.expand': 'نمایش جزئیات',
    'locked.title': 'Parallels و فایل‌های شخصی',
    'locked.sub': '{count} مورد محافظت‌شده — هرگز به‌طور خودکار حذف نمی‌شوند',
    'locked.subEmpty': 'فایل‌های شخصی و ماشین‌های مجازی اینجا فقط نمایش داده می‌شوند',
    'locked.empty': 'مورد محافظت‌شده‌ای پیدا نشد.',
    'locked.reveal': 'نمایش در Finder',
    'dup.title': 'فایل‌های تکراری',
    'dup.desc': 'یک پوشه انتخاب کنید تا فایل‌های تکراری با اندازه، BLAKE3 (جزئی و کامل) و مقایسهٔ بایت‌به‌بایت پیدا شوند. لینک‌های سخت، فایل‌های iCloud دانلودنشده و بسته‌های اتمی نادیده گرفته می‌شوند و حداقل یک نسخه از هر گروه همیشه نگه داشته می‌شود.',
    'dup.descShort': 'فایل‌های تکراری با اندازه، BLAKE3 و مقایسهٔ بایت‌به‌بایت تأیید می‌شوند؛ حداقل یک نسخه از هر گروه همیشه نگه داشته می‌شود.',
    'dup.pick': 'انتخاب پوشه و اسکن تکراری‌ها',
    'dup.rescan': 'اسکن پوشهٔ دیگر',
    'dup.scanning': 'در حال اسکن و مقایسهٔ بایت‌به‌بایت…',
    'dup.empty': 'فایل تکراری تأییدشده‌ای در این پوشه پیدا نشد.',
    'dup.scannedIn': 'پوشهٔ اسکن‌شده:',
    'dup.summary': '{files} فایل اسکن شد — {groups} گروه تکراری',
    'dup.scanFailed': 'اسکن تکراری‌ها ناموفق بود',
    'empty.noCaches': 'کش مرورگر قابل‌پاک‌سازی پیدا نشد. اگر مرورگر باز است، اول ببندید و دوباره اسکن کنید.',
    'empty.noLeftovers': 'باقی‌ماندهٔ احتمالی پیدا نشد.',
    'empty.noProtected': 'مورد محافظت‌شده‌ای پیدا نشد.',
    'empty.noDups': 'هنوز اسکن تکراری‌ها انجام نشده است.',
    'empty.scanFailedTitle': 'اسکن انجام نشد',
    'empty.retry': 'تلاش دوباره',
    'loading.scanning': 'در حال اسکن کش‌ها، باقی‌مونده‌ها و موارد محافظت‌شده…',
    'modal.cancel': 'لغو',
    'modal.confirmTrashTitle': 'تأیید انتقال به Trash',
    'modal.confirmTrashBody': '{count} مورد ({size}) با API بومی macOS به Trash منتقل می‌شود و کاملاً قابل بازگشت است. هیچ حذف دائمی انجام نمی‌شود.',
    'modal.confirmTrashNote': 'توجه: انتقال به Trash فضای دیسک را فوراً آزاد نمی‌کند؛ برای آزادسازی نهایی Trash را جداگانه خالی کنید.',
    'modal.confirmTrash': 'انتقال به Trash',
    'modal.emptyTrashTitle': 'خالی‌کردن Trash؟',
    'modal.emptyTrashBody': 'این عمل همهٔ موارد داخل Trash را برای همیشه حذف می‌کند. خالی‌کردن از طریق Finder انجام می‌شود و قابل بازگشت نیست.',
    'modal.emptyTrashCheck': 'می‌دانم و تأیید می‌کنم',
    'modal.emptyTrashConfirm': 'خالی‌کردن Trash',
    'modal.working': 'در حال انجام…',
    'result.title': 'نتیجه',
    'result.trashedCount': '{n} مورد به Trash منتقل شد',
    'result.skippedCount': '{n} مورد رد شد',
    'result.movedSize': 'حجم منتقل‌شده: {size}',
    'result.freeDelta': 'تغییر فضای آزاد: {delta}',
    'result.journal': 'ژورنال بازیابی (برای برگرداندن دستی):',
    'result.skippedList': 'جزئیات موارد ردشده یا ناموفق:',
    'result.close': 'بستن',
    'result.doneTitle': 'انجام شد',
    'emptyTrashDone': 'Trash خالی شد — فضای آزادشده: {size}',
    'emptyTrashDoneNoDelta': 'Trash خالی شد.',
    'toast.copied': 'دستور کپی شد',
    'toast.copyFailed': 'کپی نشد',
    'toast.revealed': 'در Finder نشان داده شد',
    'toast.revealFailed': 'نمایش در Finder ناموفق بود',
    'toast.previewFailed': 'ساخت پیش‌نمایش ناموفق بود',
    'toast.noSelection': 'هیچ موردی انتخاب نشده است',
    'toast.scanFailed': 'اسکن ناموفق بود',
    'toast.emptyTrashFailed': 'خالی‌کردن Trash ناموفق بود',
    'toast.diskFailed': 'به‌روزرسانی اطلاعات دیسک ناموفق بود',
    'smart.title': 'اسکن هوشمند',
    'smart.desc': 'یک دکمه برای اسکن. فقط فایل‌های موقتی امن بالای ۱۰ مگابایت برای تأیید شما آماده می‌شوند؛ باقی‌مونده‌ها و تکراری‌ها هرگز خودکار انتخاب نمی‌شوند و برای تیک دستی به بخش‌های خودشان بروید.',
    'smart.start': 'شروع اسکن هوشمند',
    'smart.again': 'اسکن هوشمند دوباره',
    'smart.willMove': 'به Trash منتقل می‌شود',
    'smart.reclaimed': 'فضای آزادشده بعد از خالی‌کردن Trash',
    'smart.approve': 'تأیید و انتقال امن‌ها به Trash ({size})',
    'smart.none': 'فایل موقتی امن بالای ۱۰ مگابایت پیدا نشد.',
    'smart.reviewNote': '{count} مورد نیازمند بررسی دستی است و خودکار انتخاب نشده است.',
    'small.title': '{count} مورد کوچک زیر ۱۰ مگابایت — جمع‌شده',
    'small.show': 'نمایش',
    'small.hide': 'پنهان‌کردن',
    'explain.cacheSafe': 'چرا؟ فایل موقتی مرورگر است و دوباره ساخته می‌شود. اگر حذف شود، اجرای بعدی مرورگر شاید کمی کندتر باشد؛ پسورد و اطلاعات شخصی دست نمی‌خورد.',
    'explain.cacheReview': 'چرا؟ فایل موقتی احتمالی است ولی نیازمند بررسی است. اگر حذف شود، برنامه آن را دوباره می‌سازد و شاید اجرای بعدی کمی کندتر شود.',
    'explain.leftover': 'چرا؟ برنامهٔ متناظرش پیدا نشد و احتمالاً باقی‌مانده است. ممکن است هنوز تنظیمات یا داده داشته باشد، پس قبل از حذف بررسی کنید.',
    'explain.duplicate': 'چرا؟ نسخهٔ یکسانِ تأییدشده با مقایسهٔ بایت‌به‌بایت است. یک نسخه همیشه نگه داشته می‌شود؛ فقط نسخه‌های اضافه به Trash می‌روند.',
  },
  en: {
    'rail.smart': 'Smart scan',
    'rail.caches': 'Caches',
    'rail.leftovers': 'Leftovers',
    'rail.duplicates': 'Duplicates',
    'rail.protected': 'Protected',
    'tab.caches': 'Caches',
    'tab.leftovers': 'Installers & leftovers',
    'tab.duplicates': 'Duplicates',
    'orb.caption': 'Safe reclaimable space',
    'disk.freeOf': 'free of',
    'footer.safeNote': 'Safe move to Trash — fully reversible',
    'footer.emptyTrash': 'Empty Trash…',
    'footer.cleanAll': 'One-click clean ({size})',
    'theme.toggle': 'Toggle theme',
    'theme.toDark': 'Switch to dark theme',
    'theme.toLight': 'Switch to light theme',
    'scan.statusScanning': 'Safe scan in progress…',
    'scan.statusReady': 'Scan complete',
    'scan.statusWaiting': 'Ready to scan',
    'scan.promptTitle': 'Scan first',
    'scan.promptDesc': 'Nothing is selected yet. Start the scan so the app can see what actually needs doing; then you choose.',
    'scan.start': 'Start scan',
    'scan.tileTemp': 'Temporary files (Cache)',
    'scan.tileLeft': 'Installers & leftovers',
    'scan.tileDup': 'Duplicates',
    'scan.tileHint': 'After the scan, each size appears here live',
    'scan.statusError': 'Scan failed',
    'scan.rescan': 'Rescan',
    'badge.safe': 'Safe',
    'badge.review': 'Review',
    'badge.reminder': 'Guidance',
    'badge.protected': 'Protected',
    'badge.survivor': 'Kept',
    'card.safePreview': 'Safe preview',
    'card.copyCommand': 'Copy command',
    'card.copied': 'Copied',
    'card.manual': "I'll do it manually",
    'card.run': 'Run in app',
    'card.running': 'Moving…',
    'card.done': 'Done',
    'card.ready': 'Ready — {size} (Trash — reversible)',
    'card.noSelection': 'No items selected in this card',
    'card.loadingPreview': 'Validating paths…',
    'card.kept': 'Kept',
    'card.keepLabel': 'This item is protected',
    'card.memberSelect': 'Select this item',
    'card.groupSelect': 'Select all items in this card',
    'card.expand': 'Show details',
    'locked.title': 'Parallels & personal files',
    'locked.sub': '{count} protected item(s) — never removed automatically',
    'locked.subEmpty': 'Personal files and virtual machines are only shown here',
    'locked.empty': 'No protected items found.',
    'locked.reveal': 'Reveal in Finder',
    'dup.title': 'Duplicate files',
    'dup.desc': 'Pick a folder and duplicate files are found by size, partial + full BLAKE3, and a byte-for-byte comparison. Hardlinks, iCloud dataless stubs and atomic bundles are skipped, and at least one copy of every group is always kept.',
    'dup.descShort': 'Duplicates are verified by size, BLAKE3 and byte-for-byte comparison; at least one copy of every group is always kept.',
    'dup.pick': 'Pick a folder & scan duplicates',
    'dup.rescan': 'Scan another folder',
    'dup.scanning': 'Scanning and comparing byte-for-byte…',
    'dup.empty': 'No verified duplicate files were found in this folder.',
    'dup.scannedIn': 'Scanned folder:',
    'dup.summary': '{files} files scanned — {groups} duplicate group(s)',
    'dup.scanFailed': 'Duplicate scan failed',
    'empty.noCaches': 'No cleanable browser cache found. If a browser is open, quit it and scan again.',
    'empty.noLeftovers': 'No possible leftovers found.',
    'empty.noProtected': 'No protected items found.',
    'empty.noDups': 'Duplicate scan has not run yet.',
    'empty.scanFailedTitle': 'Scan failed',
    'empty.retry': 'Retry',
    'loading.scanning': 'Scanning caches, leftovers and protected items…',
    'modal.cancel': 'Cancel',
    'modal.confirmTrashTitle': 'Confirm move to Trash',
    'modal.confirmTrashBody': '{count} item(s) ({size}) will be moved to Trash with the native macOS API and are fully reversible. Nothing is permanently deleted.',
    'modal.confirmTrashNote': 'Note: moving to Trash does not free disk space immediately; empty Trash separately for final free space.',
    'modal.confirmTrash': 'Move to Trash',
    'modal.emptyTrashTitle': 'Empty Trash?',
    'modal.emptyTrashBody': 'This permanently deletes everything inside Trash. It is performed via Finder and cannot be undone.',
    'modal.emptyTrashCheck': 'I understand and confirm',
    'modal.emptyTrashConfirm': 'Empty Trash',
    'modal.working': 'Working…',
    'result.title': 'Result',
    'result.trashedCount': '{n} item(s) moved to Trash',
    'result.skippedCount': '{n} item(s) skipped',
    'result.movedSize': 'Moved size: {size}',
    'result.freeDelta': 'Free space change: {delta}',
    'result.journal': 'Recovery journal (for manual restore):',
    'result.skippedList': 'Skipped or failed items:',
    'result.close': 'Close',
    'result.doneTitle': 'Done',
    'emptyTrashDone': 'Trash emptied — freed: {size}',
    'emptyTrashDoneNoDelta': 'Trash emptied.',
    'toast.copied': 'Command copied',
    'toast.copyFailed': 'Copy failed',
    'toast.revealed': 'Revealed in Finder',
    'toast.revealFailed': 'Reveal in Finder failed',
    'toast.previewFailed': 'Preview failed',
    'toast.noSelection': 'No items selected',
    'toast.scanFailed': 'Scan failed',
    'toast.emptyTrashFailed': 'Empty Trash failed',
    'toast.diskFailed': 'Could not refresh disk info',
    'smart.title': 'Smart Scan',
    'smart.desc': 'One button to scan. Only safe temporary files over 10 MB are prepared for your approval; leftovers and duplicates are never auto-selected — use their sections to tick manually.',
    'smart.start': 'Start Smart Scan',
    'smart.again': 'Smart Scan again',
    'smart.willMove': 'Will move to Trash',
    'smart.reclaimed': 'Space reclaimed after Empty Trash',
    'smart.approve': 'Approve & move safe items to Trash ({size})',
    'smart.none': 'No safe temporary files over 10 MB were found.',
    'smart.reviewNote': '{count} item(s) need manual review and were not auto-selected.',
    'small.title': '{count} small items under 10 MB — collapsed',
    'small.show': 'Show',
    'small.hide': 'Hide',
    'explain.cacheSafe': 'Why? Browser temporary files that get rebuilt. Removing them may make the next browser launch a little slower; passwords and personal data are untouched.',
    'explain.cacheReview': 'Why? Possible temporary files that need review. The app rebuilds them; the next launch may be a little slower.',
    'explain.leftover': 'Why? No matching installed app was found, so this is a possible leftover. It may still hold settings or data — review before removing.',
    'explain.duplicate': 'Why? A byte-for-byte verified identical copy. One copy is always kept; only extra copies move to Trash.',
  },
};

/* -------------------------------- State ----------------------------------- */
const state = {
  lang: 'en',
  theme: 'light',
  view: 'smart',
  report: null,
  planId: null,
  selected: new Set(),
  knownIds: new Set(),
  expanded: null,
  cardEls: new Map(),
  lockedExpanded: false,
  preview: null,
  previewSeq: 0,
  previewTimer: null,
  scanning: false,
  hasScanned: false,
  dupScanning: false,
  executing: false,
  scanError: null,
  appInfo: null,
  reducedMotion: false,
  modalOpen: false,
  modalLocked: false,
  smallExpanded: false,
};

const SMALL_LIMIT = 10 * 1024 * 1024;
const VIEW_ORDER = ['smart', 'caches', 'leftovers', 'duplicates', 'protected'];

let els = {};
let orb = null;

/* ------------------------------- Utilities -------------------------------- */
function t(key, vars) {
  const dict = STR[state.lang] || STR.fa;
  let s = dict[key];
  if (s === undefined) s = STR.en[key] !== undefined ? STR.en[key] : key;
  if (vars) {
    for (const k of Object.keys(vars)) {
      s = s.split('{' + k + '}').join(String(vars[k]));
    }
  }
  return s;
}

function bi(obj) {
  if (!obj) return '';
  if (typeof obj === 'string') return obj;
  return obj[state.lang] || obj.en || obj.fa || '';
}

function errorText(e) {
  if (!e) return '';
  if (typeof e === 'string') return e;
  if (typeof e === 'object') {
    if (e.fa || e.en) return bi(e);
    if (e.message) return e.message;
  }
  try {
    return JSON.stringify(e);
  } catch (_) {
    return String(e);
  }
}

function el(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined && text !== null) node.textContent = String(text);
  return node;
}

function svgIcon(name, cls) {
  const svg = document.createElementNS(SVG_NS, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  if (cls) svg.setAttribute('class', cls);
  const paths = ICON_PATHS[name] || [];
  for (const d of paths) {
    const p = document.createElementNS(SVG_NS, 'path');
    p.setAttribute('d', d);
    svg.appendChild(p);
  }
  return svg;
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/** Isolate a Latin/number run (e.g. "2.9 GB") inside RTL Persian sentences. */
function ltrIso(s) {
  return '\u2066' + s + '\u2069';
}

function clamp(v, min, max) {
  return Math.max(min, Math.min(max, v));
}

function fmtBytes(bytes) {
  const b = Number(bytes) || 0;
  if (b <= 0) return '0.0 GB';
  if (b >= 1e9) return (b / 1e9).toFixed(1) + ' GB';
  if (b >= 1e6) return (b / 1e6).toFixed(1) + ' MB';
  if (b >= 1e3) return Math.round(b / 1e3) + ' KB';
  return Math.round(b) + ' B';
}

function splitBytes(bytes) {
  const b = Number(bytes) || 0;
  if (b <= 0) return ['0.0', 'GB'];
  if (b >= 1e9) return [(b / 1e9).toFixed(1), 'GB'];
  if (b >= 1e6) return [(b / 1e6).toFixed(1), 'MB'];
  if (b >= 1e3) return [String(Math.round(b / 1e3)), 'KB'];
  return [String(Math.round(b)), 'B'];
}

function signedBytes(delta) {
  const d = Number(delta) || 0;
  const sign = d > 0 ? '+' : d < 0 ? '−' : '';
  return sign + fmtBytes(Math.abs(d));
}

function basename(p) {
  if (!p) return 'mac';
  const parts = String(p).split('/').filter(Boolean);
  return parts.length ? parts[parts.length - 1] : 'mac';
}

async function invoke(cmd, args) {
  const glob = window.__TAURI__ && window.__TAURI__.core;
  if (glob && typeof glob.invoke === 'function') {
    return glob.invoke(cmd, args || {});
  }
  const internals = window.__TAURI_INTERNALS__;
  if (internals && typeof internals.invoke === 'function') {
    return internals.invoke(cmd, args || {});
  }
  throw new Error('Tauri IPC is not available');
}

async function copyText(text) {
  try {
    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch (_) {
    /* fall through to execCommand */
  }
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', 'readonly');
    ta.style.position = 'fixed';
    ta.style.left = '-9999px';
    ta.style.top = '0';
    document.body.appendChild(ta);
    ta.select();
    let ok = false;
    try {
      ok = document.execCommand('copy');
    } catch (_) {
      ok = false;
    }
    ta.remove();
    return ok;
  } catch (_) {
    return false;
  }
}

/* ------------------------------- Toasts ----------------------------------- */
function showToast(text, kind) {
  if (!text) return;
  const stack = els.toastStack;
  if (!stack) return;
  const toast = el('div', 'toast' + (kind ? ' ' + kind : ''), text);
  stack.appendChild(toast);
  while (stack.children.length > 3) {
    stack.firstElementChild.remove();
  }
  setTimeout(() => {
    toast.classList.add('out');
    setTimeout(() => toast.remove(), 340);
  }, 2600);
}

/* --------------------------- Odometer numbers ----------------------------- */
function setOdometer(node, text) {
  if (!node) return;
  const target = String(text);
  if (node.dataset.text === target) return;
  node.dataset.text = target;
  const sig = target.replace(/[0-9]/g, '#');
  if (node.dataset.sig === sig && node.children.length) {
    const cols = node.querySelectorAll('.odo-col');
    let colIdx = 0;
    for (const ch of target) {
      if (ch >= '0' && ch <= '9') {
        const col = cols[colIdx++];
        const reel = col && col.firstElementChild;
        if (reel) reel.style.transform = `translateY(-${Number(ch)}em)`;
      }
    }
    return;
  }
  node.dataset.sig = sig;
  const frag = document.createDocumentFragment();
  for (const ch of target) {
    if (ch >= '0' && ch <= '9') {
      const col = el('span', 'odo-col');
      const reel = el('span', 'odo-reel');
      for (let d = 0; d < 10; d++) {
        reel.appendChild(el('span', '', String(d)));
      }
      const start = state.reducedMotion ? Number(ch) : 0;
      reel.style.transform = `translateY(-${start}em)`;
      col.appendChild(reel);
      frag.appendChild(col);
    } else {
      frag.appendChild(el('span', 'odo-static', ch === ' ' ? '\u00a0' : ch));
    }
  }
  node.replaceChildren(frag);
  if (!state.reducedMotion) {
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        const cols = node.querySelectorAll('.odo-col');
        let colIdx = 0;
        for (const ch of target) {
          if (ch >= '0' && ch <= '9') {
            const col = cols[colIdx++];
            const reel = col && col.firstElementChild;
            if (reel) reel.style.transform = `translateY(-${Number(ch)}em)`;
          }
        }
      });
    });
  }
}

/* ----------------------------- Language/Theme ----------------------------- */
function applyLangStatic() {
  document.documentElement.lang = state.lang;
  document.documentElement.dir = state.lang === 'fa' ? 'rtl' : 'ltr';
  document.querySelectorAll('[data-i18n]').forEach((node) => {
    node.textContent = t(node.dataset.i18n);
  });
  document.querySelectorAll('[data-i18n-aria]').forEach((node) => {
    node.setAttribute('aria-label', t(node.dataset.i18nAria));
  });
  if (els.langToggle) {
    els.langToggle.dataset.active = state.lang;
    els.langToggle.querySelectorAll('.seg-btn').forEach((btn) => {
      const active = btn.dataset.lang === state.lang;
      btn.classList.toggle('active', active);
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    });
  }
  applyThemeLabel();
}

function applyTheme(persist) {
  document.documentElement.dataset.theme = state.theme;
  if (persist) {
    try {
      localStorage.setItem('mmac.theme', state.theme);
    } catch (_) {
      /* ignore */
    }
  }
  applyThemeLabel();
  orbPaletteCache = null;
  if (orb) drawOrbFrame(performance.now());
}

function applyThemeLabel() {
  if (!els.themeToggle) return;
  els.themeToggle.setAttribute('aria-label', state.theme === 'light' ? t('theme.toDark') : t('theme.toLight'));
  els.themeToggle.setAttribute('title', t('theme.toggle'));
}

function setLang(lang) {
  if (lang !== 'fa' && lang !== 'en') return;
  if (state.lang === lang) return;
  state.lang = lang;
  try {
    localStorage.setItem('mmac.lang', lang);
  } catch (_) {
    /* ignore */
  }
  applyLangStatic();
  if (state.report) {
    renderAll();
    requestAnimationFrame(() => {
      positionIndicators();
      if (state.expanded) schedulePreview();
    });
  } else {
    renderCards();
    updateTotalsUI();
    updateScanStatus();
  }
}

function toggleTheme() {
  const next = state.theme === 'light' ? 'dark' : 'light';
  const apply = () => {
    state.theme = next;
    applyTheme(true);
  };
  // Radial reveal from the toggle center via the View Transitions API;
  // falls back to the normal CSS cross-fade when unavailable.
  if (!state.reducedMotion && typeof document.startViewTransition === 'function' && els.themeToggle) {
    try {
      const rect = els.themeToggle.getBoundingClientRect();
      const x = rect.left + rect.width / 2;
      const y = rect.top + rect.height / 2;
      const radius = Math.hypot(
        Math.max(x, window.innerWidth - x),
        Math.max(y, window.innerHeight - y)
      );
      const vt = document.startViewTransition(apply);
      vt.ready
        .then(() => {
          document.documentElement.animate(
            {
              clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${radius}px at ${x}px ${y}px)`],
            },
            {
              duration: 620,
              easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
              pseudoElement: '::view-transition-new(root)',
            }
          );
        })
        .catch(() => {});
      return;
    } catch (_) {
      apply();
      return;
    }
  }
  apply();
}

/* ------------------------- Selection & view helpers ----------------------- */
function candidateById(id) {
  if (!state.report) return null;
  return state.report.candidates.find((c) => c.id === id) || null;
}

function isSelectable(c) {
  return !!(c && c.selectable && c.action === 'trash' && !c.isSurvivor && !c.immutable);
}

function groupSelectedCandidates(g) {
  return g.candidates.filter((c) => isSelectable(c) && state.selected.has(c.id));
}

function groupBytes(g) {
  return g.candidates.filter(isSelectable).reduce((sum, c) => sum + (c.sizeBytes || 0), 0);
}

function explanationFor(g) {
  if (g.category === 'duplicates') return t('explain.duplicate');
  if (g.category === 'leftovers') return t('explain.leftover');
  return g.badge === 'safe' ? t('explain.cacheSafe') : t('explain.cacheReview');
}

function smartSafeCandidates() {
  if (!state.report) return [];
  return state.report.candidates.filter(
    (c) => isSelectable(c) && c.category === 'caches' && c.badge === 'safe' && (c.sizeBytes || 0) >= SMALL_LIMIT
  );
}

function selectedSummary() {
  const ids = [];
  let bytes = 0;
  if (state.report) {
    for (const c of state.report.candidates) {
      if (isSelectable(c) && state.selected.has(c.id)) {
        ids.push(c.id);
        bytes += c.sizeBytes || 0;
      }
    }
  }
  return { ids, count: ids.length, bytes };
}

function allUiGroups() {
  if (!state.report) return [];
  const groups = new Map();
  for (const c of state.report.candidates) {
    if (c.category === 'protected') continue;
    let uiKey = c.groupKey;
    let browserGroup = false;
    if (c.category === 'caches' && c.groupKey.startsWith('cache-') && c.groupKey !== 'cache-mist') {
      uiKey = 'ui-cache-browsers';
      browserGroup = true;
    }
    if (!groups.has(uiKey)) {
      groups.set(uiKey, {
        key: uiKey,
        category: c.category,
        candidates: [],
        browserGroup,
        dupGroup: c.category === 'duplicates',
      });
    }
    groups.get(uiKey).candidates.push(c);
  }
  const out = [];
  for (const g of groups.values()) {
    if (g.browserGroup) {
      const names = [];
      for (const c of g.candidates) {
        const n = c.appName || bi(c.title);
        if (!names.includes(n)) names.push(n);
      }
      g.title = { fa: 'پاک کردن فایل‌های موقتی مرورگرها (Cache)', en: 'Clean browser caches' };
      g.subtitle = {
        fa: `${names.join(' و ')} — اطلاعات شخصی و پسوردها دست نمی‌خورد`,
        en: `${names.join(', ')} — personal data and passwords are untouched`,
      };
      g.badge = 'safe';
    } else if (g.dupGroup) {
      const first = g.candidates[0];
      const survivor = g.candidates.find((c) => c.isSurvivor) || first;
      const copies = g.candidates.length;
      g.title = survivor.title;
      g.subtitle = {
        fa: `${copies} نسخهٔ یکسان — تأیید بایت‌به‌بایت با BLAKE3`,
        en: `${copies} identical copies — byte-for-byte verified with BLAKE3`,
      };
      g.badge = 'safe';
    } else {
      const c = g.candidates[0];
      g.title = c.title;
      g.subtitle = c.subtitle;
      g.badge = c.badge;
    }
    out.push(g);
  }
  // Stable category ordering for smart view: caches, leftovers, duplicates.
  const catRank = { caches: 0, leftovers: 1, duplicates: 2 };
  out.sort((a, b) => (catRank[a.category] ?? 9) - (catRank[b.category] ?? 9));
  return out;
}

function groupsForView(view) {
  if (view === 'protected') return [];
  const all = allUiGroups();
  if (view === 'smart') return all;
  return all.filter((g) => g.category === view);
}

function ensureExpanded() {
  if (state.view === 'protected' || state.view === 'smart') { state.expanded = null; return; }
  const gs = groupsForView(state.view);
  if (!gs.length) {
    state.expanded = null;
    return;
  }
  if (!state.expanded || !gs.some((g) => g.key === state.expanded)) {
    state.expanded = gs[0].key;
  }
}

function adoptReport(report, { reset = false } = {}) {
  state.report = report;
  state.planId = report.planId;
  const valid = new Set(report.candidates.map((c) => c.id));
  if (reset) {
    state.selected = new Set();
    state.knownIds = new Set();
    state.expanded = null;
    state.lockedExpanded = false;
  } else {
    state.selected = new Set([...state.selected].filter((id) => valid.has(id)));
  }
  // v1.0.1: nothing is ever preselected. The user ticks items only after
  // seeing scan results (selectedByDefault from the backend is ignored).
  state.knownIds = valid;
  state.hasScanned = true;
  state.preview = null;
  state.scanError = null;
  ensureExpanded();
}

function toggleCandidate(id, checked) {
  const c = candidateById(id);
  if (!isSelectable(c)) return;
  if (checked) state.selected.add(id);
  else state.selected.delete(id);
  afterSelectionChange();
}

function toggleGroup(g, checked) {
  for (const c of g.candidates) {
    if (!isSelectable(c)) continue;
    if (checked) state.selected.add(c.id);
    else state.selected.delete(c.id);
  }
  afterSelectionChange();
}

function syncSelectionUI() {
  document.querySelectorAll('.check[data-candidate]').forEach((check) => {
    const on = state.selected.has(check.dataset.candidate);
    check.classList.toggle('on', on);
    const input = check.querySelector('input');
    if (input) input.checked = on;
  });
  const groups = new Map(allUiGroups().map((g) => [g.key, g]));
  document.querySelectorAll('.check[data-group-check]').forEach((check) => {
    const g = groups.get(check.dataset.groupCheck);
    if (!g) return;
    const selectable = g.candidates.filter(isSelectable);
    const n = selectable.filter((c) => state.selected.has(c.id)).length;
    const all = selectable.length > 0 && n === selectable.length;
    check.classList.toggle('on', all);
    check.classList.toggle('indet', n > 0 && !all);
    const input = check.querySelector('input');
    if (input) { input.checked = all; input.indeterminate = n > 0 && !all; }
  });
}

function afterSelectionChange() {
  state.preview = null;
  // Update in place only: re-rendering the whole list replayed entrance
  // animations and made the picture jump on every tick.
  syncSelectionUI();
  updateTotalsUI();
  schedulePreview();
}

function switchView(view) {
  if (!VIEW_ORDER.includes(view) || state.view === view) return;
  const prevIdx = VIEW_ORDER.indexOf(state.view);
  const nextIdx = VIEW_ORDER.indexOf(view);
  const forward = nextIdx >= prevIdx;
  state.view = view;
  state.smallExpanded = false;
  if (view === 'protected') {
    state.lockedExpanded = true;
  } else if (view === 'smart') {
    state.lockedExpanded = false;
    state.expanded = null;
  } else {
    state.lockedExpanded = false;
    const gs = groupsForView(view);
    if (!state.expanded || !gs.some((g) => g.key === state.expanded)) {
      state.expanded = gs.length ? gs[0].key : null;
    }
  }
  state.preview = null;
  renderAll();
  // Directional cross-fade + slide on the content column.
  const cards = els.cards;
  if (cards) {
    cards.classList.remove('view-enter', 'from-left', 'from-right');
    void cards.offsetWidth;
    let from = 'from-right';
    if (state.lang === 'fa') from = forward ? 'from-left' : 'from-right';
    else from = forward ? 'from-right' : 'from-left';
    cards.classList.add('view-enter', from);
  }
  popActiveIndicators(true);
  requestAnimationFrame(() => {
    positionIndicators();
    if (state.expanded) schedulePreview();
  });
}

/* --------------------------- Indicator positioning ------------------------ */
function popActiveIndicators(animate) {
  if (!els.rail) return;
  if (animate && !state.reducedMotion) {
    const railAct = els.rail.querySelector('.rail-item.active');
    if (railAct) {
      railAct.classList.remove('pop');
      void railAct.offsetWidth;
      railAct.classList.add('pop');
      setTimeout(() => railAct.classList.remove('pop'), 540);
    }
    const tabAct = els.categoryTabs ? els.categoryTabs.querySelector('.cat-tab.active') : null;
    if (tabAct) {
      tabAct.classList.remove('pop');
      void tabAct.offsetWidth;
      tabAct.classList.add('pop');
      setTimeout(() => tabAct.classList.remove('pop'), 460);
    }
    [els.railIndicator, els.catThumb].forEach((ind) => {
      if (!ind) return;
      ind.classList.remove('moving');
      void ind.offsetWidth;
      ind.classList.add('moving');
      setTimeout(() => ind.classList.remove('moving'), 500);
    });
  }
  requestAnimationFrame(positionIndicators);
}
function positionIndicators() {
  if (!els.rail) return;
  const activeRail = els.rail.querySelector('.rail-item.active');
  if (activeRail && els.railIndicator) {
    const rr = els.rail.getBoundingClientRect();
    const ar = activeRail.getBoundingClientRect();
    els.railIndicator.style.height = ar.height + 'px';
    els.railIndicator.style.transform = `translateY(${ar.top - rr.top - els.rail.clientTop}px)`;
  }
  const activeTab = els.categoryTabs.querySelector('.cat-tab.active');
  if (activeTab && els.catThumb) {
    const cr = els.categoryTabs.getBoundingClientRect();
    const tr = activeTab.getBoundingClientRect();
    els.catThumb.style.width = tr.width + 'px';
    els.catThumb.style.height = tr.height + 'px';
    els.catThumb.style.transform = `translate(${tr.left - cr.left - els.categoryTabs.clientLeft}px, ${tr.top - cr.top - els.categoryTabs.clientTop}px)`;
    els.catThumb.classList.add('visible');
  } else if (els.catThumb) {
    els.catThumb.classList.remove('visible');
  }
}

/* ------------------------------- Rendering -------------------------------- */
function renderSkeleton() {
  if (!els.cards) return;
  const frag = document.createDocumentFragment();
  for (let i = 0; i < 3; i++) {
    frag.appendChild(el('div', 'skeleton' + (i === 2 ? ' short' : '')));
  }
  els.cards.replaceChildren(frag);
  els.cards.classList.remove('view-enter', 'from-left', 'from-right');
  els.lockedSection.replaceChildren();
  els.notices.replaceChildren();
  updateScanStatus();
}

function renderScanPrompt() {
  if (!els.cards) return;
  const card = el('div', 'empty-card scan-prompt');
  const head = el('div', 'empty-card-head');
  const ic = el('span', 'empty-icon scan-prompt-icon');
  ic.appendChild(svgIcon('sparkles'));
  head.append(ic, el('div', 'empty-title', t('scan.promptTitle')));
  const desc = el('div', 'empty-desc', t('scan.promptDesc'));
  const actions = el('div', 'empty-actions');
  const start = el('button', 'btn-accent scan-start-btn');
  start.type = 'button';
  start.append(svgIcon('refresh', 'btn-ic'), el('span', 'btn-label', t('scan.start')));
  start.addEventListener('click', () => rescan({ resetSelection: true }));
  actions.appendChild(start);
  card.append(head, desc, actions);
  const radar = el('div', 'scan-radar');
  radar.append(el('span', 'radar-ring r1'), el('span', 'radar-ring r2'), el('span', 'radar-ring r3'), el('span', 'radar-sweep'), el('span', 'radar-core'));
  const chips = [
    ['layers', 'scan.tileTemp', 'chip-a'],
    ['folder', 'scan.tileLeft', 'chip-b'],
    ['copy', 'scan.tileDup', 'chip-c'],
  ];
  for (const [icon, key, cls] of chips) {
    const chip = el('div', `radar-chip ${cls}`);
    const cic = el('span', 'radar-chip-icon');
    cic.appendChild(svgIcon(icon));
    chip.append(cic, el('span', '', t(key)));
    radar.appendChild(chip);
  }
  const hint = el('div', 'scan-tiles-hint', t('scan.tileHint'));
  els.cards.replaceChildren(card, radar, hint);
  els.lockedSection.replaceChildren();
  els.notices.replaceChildren();
  updateScanStatus();
}

function renderError(e) {
  if (!els.cards) return;
  const card = el('div', 'empty-card');
  const head = el('div', 'empty-card-head');
  const ic = el('span', 'empty-icon');
  ic.appendChild(svgIcon('warning'));
  head.append(ic, el('div', 'empty-title', t('empty.scanFailedTitle')));
  const desc = el('div', 'empty-desc', errorText(e));
  const actions = el('div', 'empty-actions');
  const retry = el('button', 'btn-accent');
  retry.type = 'button';
  retry.append(svgIcon('refresh', 'btn-ic'), el('span', 'btn-label', t('empty.retry')));
  retry.addEventListener('click', () => rescan());
  actions.appendChild(retry);
  card.append(head, desc, actions);
  els.cards.replaceChildren(card);
  els.lockedSection.replaceChildren();
  els.notices.replaceChildren();
  updateScanStatus();
}

function updateScanStatus() {
  if (!els.scanStatus) return;
  const busy = state.scanning || state.dupScanning;
  els.scanStatus.classList.toggle('busy', busy);
  els.scanStatus.classList.toggle('error', !busy && !!state.scanError);
  if (els.scanStatusText) {
    els.scanStatusText.textContent = busy
      ? t('scan.statusScanning')
      : state.scanError
      ? t('scan.statusError')
      : state.hasScanned
      ? t('scan.statusReady')
      : t('scan.statusWaiting');
  }
  if (els.rescanBtn) {
    els.rescanBtn.classList.toggle('spinning', state.scanning);
    els.rescanBtn.disabled = busy || state.executing;
  }
}

function renderNotices() {
  const box = els.notices;
  if (!box) return;
  const frag = document.createDocumentFragment();
  if (state.report && Array.isArray(state.report.notices)) {
    for (const n of state.report.notices) {
      const row = el('div', 'notice ' + (n.level || 'info'));
      row.appendChild(el('span', 'notice-dot'));
      row.appendChild(el('span', 'notice-text', bi(n.text)));
      frag.appendChild(row);
    }
  }
  box.replaceChildren(frag);
}

function renderCategorySizes() {
  if (!state.report) {
    setOdometer(els.catCachesSize, '0.0 GB');
    setOdometer(els.catLeftoversSize, '0.0 GB');
    setOdometer(els.catDuplicatesSize, '0.0 GB');
    return;
  }
  const tot = state.report.totals || {};
  setOdometer(els.catCachesSize, fmtBytes(tot.cachesBytes || 0));
  setOdometer(els.catLeftoversSize, fmtBytes(tot.leftoversBytes || 0));
  setOdometer(els.catDuplicatesSize, fmtBytes(tot.duplicatesBytes || 0));
}

function buildCheck(checked, indeterminate, label, onChange, disabled) {
  const check = el('label', 'check' + (indeterminate ? ' indet' : ''));
  const input = document.createElement('input');
  input.type = 'checkbox';
  input.checked = !!checked;
  input.indeterminate = !!indeterminate;
  input.disabled = !!disabled;
  if (label) input.setAttribute('aria-label', label);
  // Stop the click reaching the card head (which expands/collapses and
  // re-renders, discarding this label before the toggle could register).
  // Stopping propagation does not cancel the label's default activation,
  // so the wrapped input still toggles and fires change.
  check.addEventListener('click', (e) => e.stopPropagation());
  input.addEventListener('click', (e) => e.stopPropagation());
  input.addEventListener('change', () => {
    check.classList.toggle('on', input.checked);
    onChange(input.checked);
  });
  const box = el('span', 'box');
  box.appendChild(svgIcon('check', 'box-check'));
  check.append(input, box);
  if (checked) check.classList.add('on');
  return check;
}

function buildBtn(cls, iconName, labelText) {
  const btn = el('button', cls);
  btn.type = 'button';
  const ic = el('span', 'btn-ic');
  ic.appendChild(svgIcon(iconName));
  btn.append(ic, el('span', 'btn-label', labelText));
  return btn;
}

function buildMemberRow(c, g) {
  const row = el('div', 'member' + (c.isSurvivor ? ' survivor' : ''));
  if (isSelectable(c)) {
    const check = buildCheck(state.selected.has(c.id), false, t('card.memberSelect'), (checked) => {
      toggleCandidate(c.id, checked);
    });
    check.dataset.candidate = c.id;
    row.appendChild(check);
  } else {
    const lockBadge = el('span', 'member-note');
    if (c.isSurvivor) {
      lockBadge.textContent = t('card.kept');
    } else {
      lockBadge.textContent = t('badge.protected');
    }
    row.appendChild(lockBadge);
  }
  const titleText = bi(c.title);
  const pathText = c.path || '';
  const title = el('span', 'member-title', titleText);
  title.title = titleText;
  row.appendChild(title);
  const path = el('span', 'member-path', pathText);
  path.title = pathText;
  path.setAttribute('dir', 'ltr');
  row.appendChild(path);
  row.appendChild(el('span', 'member-size', fmtBytes(c.sizeBytes || 0)));
  return row;
}

function buildTerminal(g) {
  const term = el('div', 'terminal');
  const dots = el('div', 'term-dots');
  dots.append(el('span', 'td td-red'), el('span', 'td td-yellow'), el('span', 'td td-green'));
  dots.appendChild(el('span', 'term-title', 'm&mac · ' + t('card.safePreview')));
  const prompt = el('div', 'term-line');
  const user = state.appInfo && state.appInfo.homeDir ? basename(state.appInfo.homeDir) : 'mac';
  prompt.appendChild(el('span', 'term-prompt', `${user}@Mac ~ % `));
  const cmd = el('span', 'term-cmd', '…');
  prompt.appendChild(cmd);
  const out = el('div', 'term-output muted');
  const initialText = el('span', 'out-text', t('card.loadingPreview'));
  initialText.setAttribute('dir', 'auto');
  out.append(svgIcon('info'), initialText);
  term.append(dots, prompt, out);
  return { term, cmd, out };
}

function setTerminalOutput(refs, kind, text) {
  const out = refs.out;
  out.className = 'term-output' + (kind === 'ok' ? '' : ' ' + kind);
  out.replaceChildren();
  if (kind === 'loading') {
    out.appendChild(el('span', 'mini-spinner'));
  } else {
    const iconName = kind === 'ok' ? 'check' : kind === 'warn' || kind === 'err' ? 'warning' : 'info';
    out.appendChild(svgIcon(iconName));
  }
  const textSpan = el('span', 'out-text', text);
  textSpan.setAttribute('dir', 'auto');
  out.appendChild(textSpan);
}

function buildGroupCard(g) {
  const expanded = state.expanded === g.key;
  const card = el('article', 'card' + (expanded ? ' expanded' : ''));
  card.dataset.group = g.key;
  const refs = { card };

  const head = el('div', 'card-head');
  const selectable = g.candidates.filter(isSelectable);
  const selectedCount = selectable.filter((c) => state.selected.has(c.id)).length;
  const allSel = selectable.length > 0 && selectedCount === selectable.length;
  const someSel = selectedCount > 0 && !allSel;
  if (selectable.length > 0) {
    const groupCheck = buildCheck(allSel, someSel, t('card.groupSelect'), (checked) => toggleGroup(g, checked));
    groupCheck.dataset.groupCheck = g.key;
    head.appendChild(groupCheck);
  }

  const main = el('div', 'card-head-main');
  const titleRow = el('div', 'card-title-row');
  titleRow.appendChild(el('span', 'card-title', bi(g.title)));
  titleRow.appendChild(el('span', 'badge ' + g.badge, t('badge.' + g.badge)));
  titleRow.appendChild(el('span', 'card-size', fmtBytes(groupBytes(g))));
  main.appendChild(titleRow);
  main.appendChild(el('div', 'card-sub', bi(g.subtitle)));
  main.appendChild(el('div', 'card-explain', explanationFor(g)));
  head.appendChild(main);

  const chevWrap = el('span', 'chev-wrap');
  chevWrap.appendChild(svgIcon('chevron', 'chev'));
  head.appendChild(chevWrap);
  head.addEventListener('click', () => {
    state.expanded = state.expanded === g.key ? null : g.key;
    state.preview = null;
    renderCards();
    if (state.expanded) {
      schedulePreview();
      requestAnimationFrame(() => {
        const elCard = els.cards.querySelector(`[data-group="${cssEscape(g.key)}"]`);
        if (elCard) elCard.scrollIntoView({ block: 'nearest', behavior: state.reducedMotion ? 'auto' : 'smooth' });
      });
    }
  });
  card.appendChild(head);

  const expand = el('div', 'card-expand');
  const inner = el('div', 'card-expand-inner');

  if (g.candidates.length > 1 || g.dupGroup) {
    const members = el('div', 'members');
    g.candidates.forEach((c, idx) => {
      const row = buildMemberRow(c, g);
      row.style.animationDelay = Math.min(idx * 28, 240) + 'ms';
      members.appendChild(row);
    });
    inner.appendChild(members);
  }

  const termRefs = buildTerminal(g);
  refs.cmd = termRefs.cmd;
  refs.out = termRefs.out;
  inner.appendChild(termRefs.term);

  const actions = el('div', 'card-actions');
  const copyBtn = buildBtn('btn-ghost', 'copy', t('card.copyCommand'));
  copyBtn.dataset.resetIcon = 'copy';
  copyBtn.dataset.resetKey = 'card.copyCommand';
  copyBtn.disabled = true;
  copyBtn.addEventListener('click', async () => {
    const cmd = state.preview && state.preview.executable ? state.preview.command : '';
    if (!cmd) return;
    const ok = await copyText(cmd);
    if (ok) {
      flashCopied(copyBtn);
      showToast(t('toast.copied'), 'ok');
    } else {
      showToast(t('toast.copyFailed'), 'error');
    }
  });
  const manualBtn = buildBtn('btn-ghost', 'hand', t('card.manual'));
  manualBtn.addEventListener('click', () => revealGroup(g));
  const runBtn = buildBtn('btn-accent', 'play', t('card.run'));
  runBtn.dataset.resetIcon = 'play';
  runBtn.dataset.resetKey = 'card.run';
  runBtn.disabled = true;
  runBtn.addEventListener('click', () => {
    const ids = groupSelectedCandidates(g).map((c) => c.id);
    if (!ids.length) {
      showToast(t('toast.noSelection'), 'error');
      return;
    }
    openTrashConfirmModal(ids, runBtn);
  });
  refs.copyBtn = copyBtn;
  refs.runBtn = runBtn;
  actions.append(copyBtn, manualBtn, runBtn);
  inner.appendChild(actions);

  const warnBox = el('div', 'card-warnings');
  warnBox.style.display = 'none';
  inner.appendChild(warnBox);
  refs.warnBox = warnBox;

  expand.appendChild(inner);
  card.appendChild(expand);
  refs.expand = expand;
  state.cardEls.set(g.key, refs);
  return card;
}

function cssEscape(str) {
  if (window.CSS && typeof window.CSS.escape === 'function') return window.CSS.escape(str);
  return String(str).replace(/["\\]/g, '\\$&');
}

function flashCopied(btn) {
  btn.classList.add('copied');
  const ic = btn.querySelector('.btn-ic');
  if (ic) ic.replaceChildren(svgIcon('check'));
  const label = btn.querySelector('.btn-label');
  if (label) label.textContent = t('card.copied');
  clearTimeout(btn._copyTimer);
  btn._copyTimer = setTimeout(() => {
    btn.classList.remove('copied');
    if (ic) ic.replaceChildren(svgIcon('copy'));
    if (label) label.textContent = t('card.copyCommand');
  }, 1700);
}

function buildDuplicatesPanel() {
  const card = el('div', 'empty-card');
  const head = el('div', 'empty-card-head');
  const ic = el('span', 'empty-icon');
  ic.appendChild(svgIcon('duplicate'));
  head.append(ic, el('div', 'empty-title', t('dup.title')));

  const hasScanned = !!(state.report && state.report.duplicateFolders && state.report.duplicateFolders.length);
  const desc = el('div', 'empty-desc', state.dupScanning ? t('dup.scanning') : t('dup.desc'));

  const actions = el('div', 'empty-actions');
  const pickBtn = el('button', 'btn-accent' + (state.dupScanning ? ' running' : ''));
  pickBtn.type = 'button';
  if (state.dupScanning) {
    pickBtn.disabled = true;
  }
  pickBtn.append(svgIcon('folderOpen', 'btn-ic'), el('span', 'btn-label', hasScanned ? t('dup.rescan') : t('dup.pick')));
  pickBtn.addEventListener('click', runDuplicateScan);
  actions.appendChild(pickBtn);

  if (hasScanned) {
    actions.appendChild(el('span', 'card-sub', t('dup.scannedIn')));
    for (const folder of state.report.duplicateFolders) {
      const chip = el('span', 'folder-chip');
      chip.appendChild(svgIcon('folder'));
      chip.appendChild(el('span', '', folder));
      chip.setAttribute('dir', 'ltr');
      actions.appendChild(chip);
    }
  }
  card.append(head, desc, actions);

  const hasDups = state.report && state.report.candidates.some((c) => c.category === 'duplicates');
  if (hasScanned && !hasDups && !state.dupScanning) {
    card.appendChild(el('div', 'empty-desc', t('dup.empty')));
  }
  return card;
}

function buildSmartPanel() {
  const wrap = el('div', 'smart-panel');
  const card = el('div', 'empty-card smart-card');
  const head = el('div', 'empty-card-head');
  const ic = el('span', 'empty-icon scan-prompt-icon');
  ic.appendChild(svgIcon('sparkles'));
  head.append(ic, el('div', 'empty-title', t('smart.title')));
  card.append(head, el('div', 'empty-desc', t('smart.desc')));
  const actions = el('div', 'empty-actions');
  const start = el('button', 'btn-accent scan-start-btn smart-scan-btn');
  start.type = 'button';
  start.append(svgIcon('refresh', 'btn-ic'), el('span', 'btn-label', t(state.hasScanned ? 'smart.again' : 'smart.start')));
  start.addEventListener('click', () => rescan({ resetSelection: true }));
  actions.appendChild(start);
  card.appendChild(actions);
  wrap.appendChild(card);

  if (state.report) {
    const safe = smartSafeCandidates();
    const bytes = safe.reduce((sum, c) => sum + (c.sizeBytes || 0), 0);
    const reviewCount = state.report.candidates.filter(
      (c) => isSelectable(c) && c.category !== 'caches'
    ).length;
    const review = el('div', 'smart-review');
    const statA = el('div', 'smart-stat');
    statA.append(el('b', '', fmtBytes(bytes)), el('span', '', t('smart.willMove')));
    const statB = el('div', 'smart-stat');
    statB.append(el('b', '', fmtBytes(0)), el('span', '', t('smart.reclaimed')));
    review.append(statA, statB);
    wrap.appendChild(review);
    if (!safe.length) wrap.appendChild(buildEmptyNote('smart.none'));
    if (reviewCount) {
      wrap.appendChild(el('div', 'smart-note', t('smart.reviewNote', { count: reviewCount })));
    }
    const approve = el('button', 'btn-accent smart-approve-btn');
    approve.type = 'button';
    approve.disabled = !safe.length || state.executing;
    approve.append(
      svgIcon('check', 'btn-ic'),
      el('span', 'btn-label', t('smart.approve', { size: ltrIso(fmtBytes(bytes)) }))
    );
    approve.addEventListener('click', () => {
      // Approval is explicit: only safe caches are selected here, then the
      // existing confirmation modal is the final gate before any move.
      state.selected = new Set(safe.map((c) => c.id));
      updateTotalsUI();
      openTrashConfirmModal(safe.map((c) => c.id), approve);
    });
    wrap.appendChild(approve);
  }
  return wrap;
}

function renderCards() {
  const box = els.cards;
  if (!box) return;
  state.cardEls = new Map();
  if (!state.report) {
    if (state.scanning) renderSkeleton();
    else renderScanPrompt();
    return;
  }
  const frag = document.createDocumentFragment();

  if (state.view === 'protected') {
    // Protected items are rendered in the locked section below.
    box.replaceChildren(frag);
    return;
  }

  if (state.view === 'smart') {
    // Smart shows one big button + compact review only, never the detail list.
    frag.appendChild(buildSmartPanel());
    box.replaceChildren(frag);
    return;
  }

  if (state.view === 'duplicates') {
    frag.appendChild(buildDuplicatesPanel());
  }

  const groups = groupsForView(state.view);
  if (!groups.length) {
    if (state.view === 'leftovers') {
      frag.appendChild(buildEmptyNote('empty.noLeftovers'));
    } else if (state.view === 'caches') {
      frag.appendChild(buildEmptyNote('empty.noCaches'));
    } else if (state.view === 'smart' && !state.report.candidates.some((c) => c.category !== 'protected')) {
      frag.appendChild(buildEmptyNote('empty.noCaches'));
    }
  }
  const big = groups.filter((g) => groupBytes(g) >= SMALL_LIMIT);
  const small = groups.filter((g) => groupBytes(g) < SMALL_LIMIT);
  for (const g of big) frag.appendChild(buildGroupCard(g));
  if (small.length) {
    const toggle = el('button', 'small-toggle');
    toggle.type = 'button';
    toggle.setAttribute('aria-expanded', state.smallExpanded ? 'true' : 'false');
    toggle.append(
      el('span', '', t('small.title', { count: small.length })),
      el('span', 'small-toggle-action', t(state.smallExpanded ? 'small.hide' : 'small.show') + (state.smallExpanded ? ' ▴' : ' ▾'))
    );
    toggle.addEventListener('click', () => {
      state.smallExpanded = !state.smallExpanded;
      renderCards();
    });
    frag.appendChild(toggle);
    if (state.smallExpanded) {
      for (const g of small) frag.appendChild(buildGroupCard(g));
    }
  }
  box.replaceChildren(frag);
}

function buildEmptyNote(key) {
  const card = el('div', 'empty-card');
  card.appendChild(el('div', 'empty-desc', t(key)));
  return card;
}

/* ---------------------------- Locked / protected -------------------------- */
function buildProtectedItem(c) {
  const item = el('div', 'protected-item');
  const top = el('div', 'protected-item-top');
  top.appendChild(el('span', 'protected-item-title', bi(c.title)));
  if (c.action === 'reminderOnly') top.appendChild(el('span', 'badge reminder', t('badge.reminder')));
  else top.appendChild(el('span', 'badge protected', t('badge.protected')));
  if (c.sizeBytes > 0) top.appendChild(el('span', 'protected-item-size', fmtBytes(c.sizeBytes)));
  item.appendChild(top);
  item.appendChild(el('div', 'protected-item-sub', bi(c.subtitle)));
  if (c.note) item.appendChild(el('div', 'protected-item-note', bi(c.note)));
  if (c.path) {
    const p = el('div', 'protected-item-path', c.path);
    p.setAttribute('dir', 'ltr');
    item.appendChild(p);
  }
  const actions = el('div', 'protected-item-actions');
  const revealBtn = buildBtn('btn-ghost', 'reveal', t('locked.reveal'));
  revealBtn.addEventListener('click', () => revealCandidate(c.id));
  actions.appendChild(revealBtn);
  item.appendChild(actions);
  return item;
}

function renderLocked() {
  const box = els.lockedSection;
  if (!box) return;
  if (!state.report || state.view !== 'protected') {
    box.replaceChildren();
    return;
  }
  const protectedCands = state.report.candidates.filter((c) => c.category === 'protected');
  const expanded = state.view === 'protected' ? true : state.lockedExpanded;
  const card = el('div', 'locked-card' + (expanded ? ' expanded' : ''));

  const head = el('div', 'locked-head');
  const ic = el('span', 'locked-ic');
  ic.appendChild(svgIcon('lock'));
  const main = el('div', 'locked-head-main');
  main.appendChild(el('div', 'locked-title', t('locked.title')));
  main.appendChild(
    el(
      'div',
      'locked-sub',
      protectedCands.length ? t('locked.sub', { count: protectedCands.length }) : t('locked.subEmpty')
    )
  );
  head.append(ic, main);
  head.appendChild(el('span', 'badge protected', t('badge.protected')));
  const chevWrap = el('span', 'chev-wrap');
  chevWrap.appendChild(svgIcon('chevron', 'chev'));
  head.appendChild(chevWrap);
  head.addEventListener('click', () => {
    if (state.view === 'protected') return;
    state.lockedExpanded = !state.lockedExpanded;
    renderLocked();
  });
  card.appendChild(head);

  const expand = el('div', 'card-expand');
  const inner = el('div', 'card-expand-inner');
  const list = el('div', 'protected-list');
  if (protectedCands.length) {
    for (const c of protectedCands) list.appendChild(buildProtectedItem(c));
  } else {
    list.appendChild(el('div', 'protected-item-sub', t('locked.empty')));
  }
  inner.appendChild(list);
  expand.appendChild(inner);
  card.appendChild(expand);
  box.replaceChildren(card);
}

/* ------------------------------- Disk / totals ----------------------------- */
function updateTotalsUI() {
  if (!state.report) {
    setOdometer(els.orbNumber, '0.0');
    if (els.orbUnit) els.orbUnit.textContent = 'GB';
    if (els.cleanAllLabel) {
      els.cleanAllLabel.textContent = t('footer.cleanAll', { size: ltrIso(fmtBytes(0)) });
    }
    updateActionAvailability();
    return;
  }
  const sum = selectedSummary();
  const [num, unit] = splitBytes(sum.bytes);
  setOdometer(els.orbNumber, num);
  if (els.orbUnit) els.orbUnit.textContent = unit;
  if (els.cleanAllLabel) {
    els.cleanAllLabel.textContent = t('footer.cleanAll', { size: ltrIso(fmtBytes(sum.bytes)) });
  }
  const disk = state.report.disk || {};
  if (els.diskFree) els.diskFree.textContent = disk.available ? fmtBytes(disk.freeBytes) : '—';
  if (els.diskTotal) els.diskTotal.textContent = disk.available ? fmtBytes(disk.totalBytes) : '—';
  if (els.diskFill) {
    const pct = disk.available ? clamp(Number(disk.freePercent) || 0, 0, 100) : 0;
    els.diskFill.style.width = pct.toFixed(1) + '%';
  }
  if (els.diskSub) {
    els.diskSub.textContent = disk.snapshotsNote ? bi(disk.snapshotsNote) : '';
  }
  updateActionAvailability();
}

function updateActionAvailability() {
  const busy = state.scanning || state.executing || state.dupScanning;
  const sum = selectedSummary();
  if (els.cleanAllBtn) {
    const canRun = !busy && sum.count > 0 && !!state.report;
    els.cleanAllBtn.disabled = !canRun;
    if (!state.executing) {
      els.cleanAllBtn.classList.remove('running', 'done');
    }
  }
  if (els.emptyTrashBtn) els.emptyTrashBtn.disabled = state.executing;
  if (els.rescanBtn) els.rescanBtn.disabled = busy;
  updateScanStatus();
}

function renderActiveStates() {
  if (els.rail) {
    els.rail.querySelectorAll('.rail-item').forEach((item) => {
      item.classList.toggle('active', item.dataset.view === state.view);
    });
  }
  if (els.categoryTabs) {
    let activeTab = null;
    if (state.view === 'smart') activeTab = 'caches';
    else if (state.view === 'caches' || state.view === 'leftovers' || state.view === 'duplicates') activeTab = state.view;
    els.categoryTabs.querySelectorAll('.cat-tab').forEach((tab) => {
      const active = tab.dataset.tab === activeTab;
      tab.classList.toggle('active', active);
      tab.setAttribute('aria-selected', active ? 'true' : 'false');
    });
  }
}

function renderAll() {
  renderActiveStates();
  renderCategorySizes();
  renderNotices();
  renderCards();
  renderLocked();
  updateTotalsUI();
  updateScanStatus();
  requestAnimationFrame(() => {
    positionIndicators();
    if (state.expanded) schedulePreview();
  });
}

/* ----------------------------- Preview logic ------------------------------ */
function schedulePreview() {
  clearTimeout(state.previewTimer);
  state.previewTimer = setTimeout(refreshPreview, 70);
}

async function refreshPreview() {
  const gs = groupsForView(state.view);
  const g = gs.find((x) => x.key === state.expanded);
  if (!g) return;
  const refs = state.cardEls.get(g.key);
  if (!refs) return;
  const ids = groupSelectedCandidates(g).map((c) => c.id);
  const seq = ++state.previewSeq;

  if (!ids.length) {
    state.preview = null;
    refs.cmd.textContent = '—';
    setTerminalOutput(refs, 'muted', t('card.noSelection'));
    refs.copyBtn.disabled = true;
    refs.runBtn.disabled = true;
    renderWarnings(refs, []);
    return;
  }

  refs.cmd.textContent = '…';
  refs.copyBtn.disabled = true;
  refs.runBtn.disabled = true;
  setTerminalOutput(refs, 'loading', t('card.loadingPreview'));

  try {
    const preview = await invoke('get_plan_preview', {
      planId: state.planId,
      candidateIds: ids,
    });
    if (seq !== state.previewSeq) return;
    // Make sure the card is still the expanded one.
    if (state.expanded !== g.key) return;
    state.preview = preview;
    refs.cmd.textContent = preview.command || '—';
    if (preview.executable) {
      setTerminalOutput(refs, 'ok', t('card.ready', { size: ltrIso(fmtBytes(preview.totalBytes)) }));
      refs.copyBtn.disabled = false;
      refs.runBtn.disabled = state.executing;
    } else {
      setTerminalOutput(refs, 'warn', bi(preview.blockedReason) || t('toast.previewFailed'));
      refs.copyBtn.disabled = true;
      refs.runBtn.disabled = true;
    }
    renderWarnings(refs, preview.warnings || []);
  } catch (e) {
    if (seq !== state.previewSeq) return;
    state.preview = null;
    refs.cmd.textContent = '—';
    setTerminalOutput(refs, 'err', errorText(e));
    refs.copyBtn.disabled = true;
    refs.runBtn.disabled = true;
    renderWarnings(refs, []);
  }
}

function renderWarnings(refs, warnings) {
  const box = refs.warnBox;
  if (!box) return;
  box.replaceChildren();
  if (!warnings.length) {
    box.style.display = 'none';
    return;
  }
  box.style.display = 'flex';
  for (const w of warnings) {
    const row = el('div', 'card-warning');
    row.append(svgIcon('info'), el('span', '', bi(w)));
    box.appendChild(row);
  }
}

async function revealGroup(g) {
  const cands = g.candidates.slice(0, 6);
  let ok = 0;
  for (const c of cands) {
    try {
      await invoke('reveal_in_finder', { candidateId: c.id });
      ok++;
    } catch (e) {
      showToast(errorText(e) || t('toast.revealFailed'), 'error');
      break;
    }
  }
  if (ok > 0) showToast(t('toast.revealed'), 'ok');
}

async function revealCandidate(candidateId) {
  try {
    await invoke('reveal_in_finder', { candidateId });
    showToast(t('toast.revealed'), 'ok');
  } catch (e) {
    showToast(errorText(e) || t('toast.revealFailed'), 'error');
  }
}

/* ----------------------------- Scanning logic ----------------------------- */
async function rescan(opts = {}) {
  if (state.scanning) return;
  state.scanning = true;
  state.scanError = null;
  if (!opts.silent) {
    updateScanStatus();
    if (!state.report) renderSkeleton();
  }
  updateActionAvailability();
  try {
    const report = await invoke('scan_mac');
    adoptReport(report, { reset: opts.resetSelection !== false });
    state.scanning = false;
    state.scanError = null;
    renderAll();
    positionIndicators();
    scheduleOrbResize();
  } catch (e) {
    state.scanning = false;
    state.scanError = errorText(e);
    if (!state.report) {
      renderError(e);
    } else {
      renderAll();
      showToast(t('toast.scanFailed') + ': ' + state.scanError, 'error');
    }
  }
  updateActionAvailability();
}

async function runDuplicateScan() {
  if (state.dupScanning || state.executing || !state.report) return;
  let folder = null;
  try {
    folder = await invoke('pick_folder');
  } catch (e) {
    showToast(errorText(e), 'error');
    return;
  }
  if (!folder) return;
  state.dupScanning = true;
  state.preview = null;
  renderAll();
  try {
    const report = await invoke('scan_duplicates', {
      planId: state.planId,
      folder,
    });
    adoptReport(report, { reset: false });
    state.dupScanning = false;
    state.view = 'duplicates';
    const gs = groupsForView('duplicates');
    state.expanded = gs.length ? gs[0].key : null;
    renderAll();
    requestAnimationFrame(() => {
      positionIndicators();
      if (state.expanded) schedulePreview();
      if (els.cardsColumn) els.cardsColumn.scrollTop = 0;
    });
  } catch (e) {
    state.dupScanning = false;
    renderAll();
    showToast(t('dup.scanFailed') + ': ' + errorText(e), 'error');
  }
}

async function refreshDisk() {
  try {
    const disk = await invoke('get_disk_info');
    if (state.report) {
      state.report.disk = disk;
      updateTotalsUI();
    }
  } catch (e) {
    showToast(t('toast.diskFailed'), 'error');
  }
}

/* --------------------------- Button state helpers ------------------------- */
function setBtnRunning(btn) {
  if (!btn) return;
  if (btn.classList.contains('primary-action')) {
    btn.classList.remove('done');
    btn.classList.add('running');
    btn.disabled = true;
  } else {
    btn.classList.remove('done');
    btn.classList.add('running');
    btn.disabled = true;
  }
}

function setBtnDone(btn) {
  if (!btn) return;
  btn.classList.remove('running');
  btn.classList.add('done');
  if (!btn.classList.contains('primary-action')) {
    const ic = btn.querySelector('.btn-ic');
    if (ic) ic.replaceChildren(svgIcon('check'));
  }
  const label = btn.querySelector('.btn-label');
  if (label) label.textContent = t('card.done');
}

function resetBtnState(btn) {
  if (!btn) return;
  btn.classList.remove('running', 'done');
  btn.disabled = false;
  if (!btn.classList.contains('primary-action') && btn.dataset.resetIcon) {
    const ic = btn.querySelector('.btn-ic');
    if (ic) ic.replaceChildren(svgIcon(btn.dataset.resetIcon));
    const label = btn.querySelector('.btn-label');
    if (label && btn.dataset.resetKey) label.textContent = t(btn.dataset.resetKey);
  }
}

/* -------------------------------- Modals ---------------------------------- */
function openModal() {
  if (!els.modalBackdrop) return;
  els.modalBackdrop.hidden = false;
  void els.modalBackdrop.offsetWidth;
  els.modalBackdrop.classList.add('show');
  state.modalOpen = true;
}

function closeModal(force) {
  if (state.modalLocked && !force) return;
  if (!els.modalBackdrop) return;
  els.modalBackdrop.classList.remove('show');
  state.modalOpen = false;
  state.modalLocked = false;
  setTimeout(() => {
    if (!state.modalOpen) {
      els.modalBackdrop.hidden = true;
      els.modal.replaceChildren();
    }
  }, 280);
}

function showModalError(err) {
  if (!els.modal) return;
  let box = els.modal.querySelector('.modal-error');
  if (!box) {
    box = el('div', 'modal-error');
    const actions = els.modal.querySelector('.modal-actions');
    if (actions) els.modal.insertBefore(box, actions);
    else els.modal.appendChild(box);
  }
  box.textContent = errorText(err);
}

function modalHead(iconName, iconClass, titleText) {
  const head = el('div', 'modal-head');
  const ic = el('div', 'modal-ic' + (iconClass ? ' ' + iconClass : ''));
  ic.appendChild(svgIcon(iconName));
  head.append(ic, el('div', 'modal-title', titleText));
  return head;
}

function openTrashConfirmModal(ids, sourceBtn) {
  if (state.executing) return;
  const cands = ids.map(candidateById).filter(Boolean);
  if (!cands.length) {
    showToast(t('toast.noSelection'), 'error');
    return;
  }
  const bytes = cands.reduce((s, c) => s + (c.sizeBytes || 0), 0);

  const head = modalHead('trash', '', t('modal.confirmTrashTitle'));
  const body = el('div', 'modal-body');
  body.appendChild(el('p', '', t('modal.confirmTrashBody', { count: cands.length, size: ltrIso(fmtBytes(bytes)) })));
  body.appendChild(el('p', 'modal-note', t('modal.confirmTrashNote')));

  const actions = el('div', 'modal-actions');
  const cancel = el('button', 'btn-ghost', t('modal.cancel'));
  cancel.type = 'button';
  const confirm = buildBtn('btn-accent', 'check', t('modal.confirmTrash'));
  cancel.addEventListener('click', () => closeModal());
  confirm.addEventListener('click', () => {
    if (state.executing) return;
    state.modalLocked = true;
    cancel.disabled = true;
    confirm.disabled = true;
    confirm.classList.remove('done');
    confirm.classList.add('running');
    performExecute(ids, sourceBtn, confirm, cancel);
  });
  actions.append(cancel, confirm);
  els.modal.replaceChildren(head, body, actions);
  openModal();
  cancel.focus();
}

async function performExecute(ids, sourceBtn, modalConfirmBtn, modalCancelBtn) {
  if (state.executing) return;
  state.executing = true;
  setBtnRunning(sourceBtn);
  setBtnRunning(els.cleanAllBtn);
  updateActionAvailability();
  try {
    const report = await invoke('execute_plan', {
      planId: state.planId,
      candidateIds: ids,
    });
    state.executing = false;
    setBtnDone(sourceBtn);
    setBtnDone(els.cleanAllBtn);
    await sleep(360);
    closeModal(true);
    showResultModal(report);
    await rescan({ silent: true, resetSelection: true });
    resetBtnState(sourceBtn);
    resetBtnState(els.cleanAllBtn);
    updateActionAvailability();
    updateTotalsUI();
  } catch (e) {
    state.executing = false;
    state.modalLocked = false;
    resetBtnState(sourceBtn);
    resetBtnState(els.cleanAllBtn);
    if (modalConfirmBtn) {
      modalConfirmBtn.disabled = false;
      modalConfirmBtn.classList.remove('running');
    }
    if (modalCancelBtn) modalCancelBtn.disabled = false;
    showModalError(e);
    updateActionAvailability();
    updateTotalsUI();
  }
}

function showResultModal(r) {
  const files = (r.results || []).filter((x) => x.status !== 'trashed');
  const iconClass = r.skippedCount > 0 ? 'warn' : 'ok';
  const iconName = r.skippedCount > 0 ? 'warning' : 'check';
  const head = modalHead(iconName, iconClass, t('result.title'));

  const body = el('div', 'modal-body');
  const stats = el('div', 'modal-stats');
  stats.appendChild(el('span', 'stat-pill ok', t('result.trashedCount', { n: r.trashedCount })));
  if (r.skippedCount > 0) {
    stats.appendChild(el('span', 'stat-pill skip', t('result.skippedCount', { n: r.skippedCount })));
  }
  stats.appendChild(el('span', 'stat-pill', t('result.movedSize', { size: ltrIso(fmtBytes(r.bytesMovedToTrash)) })));
  stats.appendChild(el('span', 'stat-pill', t('result.freeDelta', { delta: ltrIso(signedBytes(r.freeDeltaBytes)) })));
  body.appendChild(stats);

  const note = el('p', 'modal-note', bi(r.note));
  note.style.marginTop = '12px';
  body.appendChild(note);

  if (Array.isArray(r.warnings) && r.warnings.length) {
    for (const w of r.warnings) {
      const p = el('p', 'modal-note', '• ' + bi(w));
      body.appendChild(p);
    }
  }

  const journalLabel = el('p', 'modal-note', t('result.journal'));
  journalLabel.style.marginTop = '10px';
  body.appendChild(journalLabel);
  const journalPath = el('span', 'modal-path', r.journalPath || '');
  journalPath.setAttribute('dir', 'ltr');
  body.appendChild(journalPath);

  if (files.length) {
    body.appendChild(el('p', 'modal-note', t('result.skippedList')));
    const list = el('ul', 'modal-list');
    for (const item of files) {
      const li = el('li');
      const line = el('div', '', `${item.path} — ${item.status}`);
      li.appendChild(line);
      if (item.message) li.appendChild(el('div', 'modal-note', bi(item.message)));
      const p = el('span', 'modal-path', item.path || '');
      p.setAttribute('dir', 'ltr');
      li.appendChild(p);
      list.appendChild(li);
    }
    body.appendChild(list);
  }

  const actions = el('div', 'modal-actions');
  const closeBtn = buildBtn('btn-accent', 'check', t('result.close'));
  closeBtn.addEventListener('click', () => closeModal(true));
  actions.appendChild(closeBtn);
  els.modal.replaceChildren(head, body, actions);
  openModal();
  closeBtn.focus();
}

function openEmptyTrashModal() {
  if (state.executing) return;
  const head = modalHead('trash', 'danger', t('modal.emptyTrashTitle'));
  const body = el('div', 'modal-body');
  body.appendChild(el('p', '', t('modal.emptyTrashBody')));

  const checkLabel = el('label', 'modal-check');
  const input = document.createElement('input');
  input.type = 'checkbox';
  input.id = 'emptyTrashCheckInput';
  const box = el('span', 'box');
  const checker = el('span', 'check');
  checker.append(input, box);
  checkLabel.append(checker, el('span', '', t('modal.emptyTrashCheck')));
  body.appendChild(checkLabel);

  const actions = el('div', 'modal-actions');
  const cancel = el('button', 'btn-ghost', t('modal.cancel'));
  cancel.type = 'button';
  const confirm = buildBtn('btn-accent btn-danger', 'trash', t('modal.emptyTrashConfirm'));
  confirm.disabled = true;
  input.addEventListener('change', () => {
    confirm.disabled = !input.checked;
  });
  cancel.addEventListener('click', () => closeModal());
  confirm.addEventListener('click', async () => {
    if (!input.checked || state.executing) return;
    state.modalLocked = true;
    cancel.disabled = true;
    confirm.disabled = true;
    confirm.classList.add('running');
    try {
      const res = await invoke('empty_trash_confirmed', { confirm: true });
      state.modalLocked = false;
      closeModal(true);
      const delta = Number(res.freeDeltaBytes) || 0;
      if (delta > 0) showToast(t('emptyTrashDone', { size: ltrIso(fmtBytes(delta)) }), 'ok');
      else showToast(t('emptyTrashDoneNoDelta'), 'ok');
      await refreshDisk();
    } catch (e) {
      state.modalLocked = false;
      cancel.disabled = false;
      confirm.disabled = false;
      confirm.classList.remove('running');
      showModalError(e);
    }
  });
  actions.append(cancel, confirm);
  els.modal.replaceChildren(head, body, actions);
  openModal();
  cancel.focus();
}

/* ------------------------------ Orb canvas -------------------------------- */
let orbPaletteCache = null;
function cachedOrbPalette() {
  if (!orbPaletteCache) orbPaletteCache = readOrbPalette();
  return orbPaletteCache;
}

function readOrbPalette() {
  const cs = getComputedStyle(document.documentElement);
  const pick = (name, fallback) => (cs.getPropertyValue(name) || '').trim() || fallback;
  return {
    s1: pick('--orb-sphere-1', '#eaf7ff'),
    s2: pick('--orb-sphere-2', '#9ed8ff'),
    s3: pick('--orb-sphere-3', '#3995ea'),
    s4: pick('--orb-sphere-4', '#0c3f82'),
    ring: pick('--orb-ring', 'rgba(168, 220, 255, 0.85)'),
    ringSoft: pick('--orb-ring-soft', 'rgba(120, 190, 250, 0.4)'),
    dark: document.documentElement.dataset.theme === 'dark',
  };
}

function mulberry32(seed) {
  let a = seed >>> 0;
  return function () {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function seedOrbStars() {
  const rand = mulberry32(20261229);
  const stars = [];
  for (let i = 0; i < 340; i++) {
    // Uniform-ish points inside the unit circle.
    const angle = rand() * Math.PI * 2;
    const radius = Math.sqrt(rand()) * 0.95;
    stars.push({
      angle,
      radius,
      size: 0.45 + rand() * 1.55,
      baseAlpha: 0.28 + rand() * 0.62,
      phase: rand() * Math.PI * 2,
      speed: 0.05 + rand() * 0.11,
      big: rand() > 0.93,
    });
  }
  orb.stars = stars;
}

function setupOrb() {
  const canvas = els.orbCanvas;
  if (!canvas) return;
  const ctx = canvas.getContext('2d');
  orb = { canvas, ctx, size: 400, stars: [], raf: 0, start: performance.now() };
  seedOrbStars();
  scheduleOrbResize();
  startOrbLoop();
}

function startOrbLoop() {
  if (!orb || orb.raf) return;
  if (state.reducedMotion) {
    drawOrbFrame(performance.now());
    return;
  }
  const loop = (now) => {
    if (!document.hidden) drawOrbFrame(now);
    orb.raf = requestAnimationFrame(loop);
  };
  orb.raf = requestAnimationFrame(loop);
}

function stopOrbLoop() {
  if (orb && orb.raf) cancelAnimationFrame(orb.raf);
  if (orb) orb.raf = 0;
}

let orbResizeTimer = null;
function scheduleOrbResize() {
  clearTimeout(orbResizeTimer);
  orbResizeTimer = setTimeout(resizeOrbCanvas, 30);
}

function resizeOrbCanvas() {
  if (!orb) return;
  const rect = orb.canvas.getBoundingClientRect();
  const cssSize = Math.max(240, Math.round(rect.width || 400));
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  orb.canvas.width = Math.round(cssSize * dpr);
  orb.canvas.height = Math.round(cssSize * dpr);
  orb.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  orb.size = cssSize;
  drawOrbFrame(performance.now());
}

function drawOrbFrame(now) {
  if (!orb) return;
  const ctx = orb.ctx;
  const s = orb.size;
  const cx = s / 2;
  const cy = s / 2;
  const R = s * 0.33;
  const t = (now - orb.start) / 1000;
  const palette = cachedOrbPalette();

  ctx.clearRect(0, 0, s, s);

  // Halo glow behind the orb.
  const halo = ctx.createRadialGradient(cx, cy, R * 0.55, cx, cy, s * 0.49);
  if (palette.dark) {
    halo.addColorStop(0, 'rgba(79, 209, 176, 0.28)');
    halo.addColorStop(0.55, 'rgba(79, 209, 176, 0.10)');
    halo.addColorStop(1, 'rgba(79, 209, 176, 0)');
  } else {
    halo.addColorStop(0, 'rgba(96, 178, 250, 0.34)');
    halo.addColorStop(0.55, 'rgba(140, 205, 255, 0.16)');
    halo.addColorStop(1, 'rgba(140, 205, 255, 0)');
  }
  ctx.fillStyle = halo;
  ctx.beginPath();
  ctx.arc(cx, cy, s * 0.49, 0, Math.PI * 2);
  ctx.fill();

  // Back rings (behind sphere).
  drawRing(ctx, cx, cy, s, palette, -0.36 + Math.sin(t * 0.11) * 0.05, 0.34, 0.42, -2.35 + t * 0.16, 0.55 + t * 0.16, 0.45, false);
  drawRing(ctx, cx, cy, s, palette, -0.42 + Math.cos(t * 0.09) * 0.04, 0.26, 0.47, 0.4 - t * 0.11, 2.6 - t * 0.11, 0.3, false);

  drawRing(ctx, cx, cy, s, palette, -0.36, 0.34, 0.385, 0, Math.PI * 2, 0.28, false);
  drawRing(ctx, cx, cy, s, palette, -0.36, 0.34, 0.455, 0, Math.PI * 2, 0.2, false);
  drawSatellites(ctx, cx, cy, s, t, palette, false);

  // Sphere.
  ctx.save();
  ctx.beginPath();
  ctx.arc(cx, cy, R, 0, Math.PI * 2);
  ctx.clip();

  const sphere = ctx.createRadialGradient(cx - R * 0.34, cy - R * 0.38, R * 0.06, cx, cy, R * 1.25);
  sphere.addColorStop(0, palette.s1);
  sphere.addColorStop(0.26, palette.s2);
  sphere.addColorStop(0.62, palette.s3);
  sphere.addColorStop(1, palette.s4);
  ctx.fillStyle = sphere;
  ctx.fillRect(cx - R, cy - R, R * 2, R * 2);

  // Deep edge shading bottom-right.
  const edge = ctx.createRadialGradient(cx - R * 0.2, cy - R * 0.25, R * 0.4, cx + R * 0.25, cy + R * 0.3, R * 1.35);
  edge.addColorStop(0, 'rgba(0,0,0,0)');
  edge.addColorStop(0.72, 'rgba(4, 28, 66, 0.12)');
  edge.addColorStop(1, 'rgba(3, 20, 52, 0.55)');
  ctx.fillStyle = edge;
  ctx.fillRect(cx - R, cy - R, R * 2, R * 2);

  // Stars inside sphere.
  for (const star of orb.stars) {
    const a = star.angle + t * star.speed; // visible rotation, differential by radius feel
    const rr = star.radius * R * 0.94;
    const sx = cx + Math.cos(a) * rr;
    const sy = cy + Math.sin(a) * rr;
    const twinkle = 0.72 + 0.28 * Math.sin(t * (0.9 + star.speed * 6) + star.phase);
    const alpha = clamp(star.baseAlpha * twinkle, 0, 1);
    const size = star.big ? star.size * 1.35 : star.size;
    ctx.beginPath();
    ctx.fillStyle = `rgba(255,255,255,${alpha.toFixed(3)})`;
    ctx.arc(sx, sy, size, 0, Math.PI * 2);
    ctx.fill();
    if (star.big) {
      const glow = ctx.createRadialGradient(sx, sy, 0, sx, sy, size * 5.5);
      glow.addColorStop(0, `rgba(255,255,255,${(alpha * 0.35).toFixed(3)})`);
      glow.addColorStop(1, 'rgba(255,255,255,0)');
      ctx.fillStyle = glow;
      ctx.beginPath();
      ctx.arc(sx, sy, size * 5.5, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // Dotted star texture like jacobism.loc.cc: rotating lat/long dot lattice.
  ctx.save();
  for (let lat = -5; lat <= 5; lat++) {
    const phi = (lat / 6) * Math.PI * 0.5;
    const ringR = Math.cos(phi) * R * 0.96;
    const yOff = Math.sin(phi) * R * 0.96;
    const count = Math.max(8, Math.round(26 * Math.cos(phi)));
    for (let i = 0; i < count; i++) {
      const a = (i / count) * Math.PI * 2 + t * 0.07 + lat * 0.35;
      const sx = cx + Math.cos(a) * ringR;
      const sy = cy + yOff + Math.sin(a) * ringR * 0.16;
      const depth = (Math.sin(a) + 1) / 2;
      ctx.beginPath();
      ctx.fillStyle = `rgba(255,255,255,${(0.14 + depth * 0.5).toFixed(3)})`;
      ctx.arc(sx, sy, 0.8 + depth * 1.1, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  ctx.restore();

  // Specular highlight crescent top-left.
  ctx.save();
  ctx.globalCompositeOperation = 'screen';
  const hx = cx - R * 0.38 + Math.sin(t * 0.35) * R * 0.05;
  const hy = cy - R * 0.42 + Math.cos(t * 0.28) * R * 0.04;
  const spec = ctx.createRadialGradient(hx, hy, 0, hx, hy, R * 0.8);
  spec.addColorStop(0, 'rgba(255,255,255,0.55)');
  spec.addColorStop(0.5, 'rgba(255,255,255,0.12)');
  spec.addColorStop(1, 'rgba(255,255,255,0)');
  ctx.fillStyle = spec;
  ctx.fillRect(cx - R, cy - R, R * 2, R * 2);
  ctx.restore();

  ctx.restore(); // end sphere clip

  // Rim light.
  ctx.save();
  ctx.strokeStyle = palette.dark ? 'rgba(190, 255, 238, 0.5)' : 'rgba(255, 255, 255, 0.65)';
  ctx.lineWidth = Math.max(1.2, s * 0.004);
  ctx.beginPath();
  ctx.arc(cx, cy, R - ctx.lineWidth / 2, -Math.PI * 0.92, -Math.PI * 0.12);
  ctx.stroke();
  ctx.restore();

  // Front ring arcs (in front of sphere).
  drawRing(ctx, cx, cy, s, palette, -0.36 + Math.sin(t * 0.11) * 0.05, 0.34, 0.42, 0.62 + t * 0.16, 2.5 + t * 0.16, 0.98, true);
  drawRing(ctx, cx, cy, s, palette, -0.42 + Math.cos(t * 0.09) * 0.04, 0.26, 0.47, -2.0 - t * 0.11, -0.35 - t * 0.11, 0.75, true);

  // Bright diagonal crescent ring segment (signature look).
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(-0.62 + Math.sin(t * 0.13) * 0.07);
  ctx.globalAlpha = 0.85;
  ctx.strokeStyle = palette.ring;
  ctx.lineWidth = Math.max(2.2, s * 0.011);
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.ellipse(0, 0, s * 0.395, s * 0.145, 0, -0.25, 0.85);
  ctx.stroke();
  ctx.restore();

  drawRing(ctx, cx, cy, s, palette, -0.36, 0.34, 0.385, 0.15, Math.PI * 0.95, 0.55, true);
  drawSatellites(ctx, cx, cy, s, t, palette, true);

  // Small sparkles around the ring.
  const sparkleAngles = [-0.7, 0.35, 2.2];
  for (let i = 0; i < sparkleAngles.length; i++) {
    const ang = sparkleAngles[i] + t * 0.14 * (i % 2 ? -1 : 1);
    const rr = s * 0.435;
    const sx = cx + Math.cos(ang) * rr;
    const sy = cy + Math.sin(ang) * rr * 0.72;
    const pulse = 0.55 + 0.45 * Math.sin(t * 1.4 + i * 1.7);
    ctx.save();
    ctx.globalAlpha = 0.5 + 0.3 * pulse;
    ctx.strokeStyle = palette.ring;
    ctx.lineWidth = Math.max(1, s * 0.0035);
    ctx.beginPath();
    const arm = s * 0.014 * (0.7 + 0.3 * pulse);
    ctx.moveTo(sx - arm, sy);
    ctx.lineTo(sx + arm, sy);
    ctx.moveTo(sx, sy - arm);
    ctx.lineTo(sx, sy + arm);
    ctx.stroke();
    ctx.restore();
  }
}

// Three glossy satellite orbs orbiting on tilted ellipses, like jacobism.loc.cc:
// larger/brighter in front, smaller/dimmer behind the sphere.
function drawSatellites(ctx, cx, cy, s, t, palette, front) {
  const sats = [
    { speed: 0.42, phase: 0.4, rx: 0.435, squash: 0.36, rot: -0.36, size: 0.056, icon: '\u{1F9F9}' },
    { speed: -0.31, phase: 2.5, rx: 0.465, squash: 0.27, rot: -0.42, size: 0.046, icon: '\u{1FAA3}' },
    { speed: 0.55, phase: 4.4, rx: 0.405, squash: 0.44, rot: -0.3, size: 0.04, icon: '\u2728' },
  ];
  for (const sat of sats) {
    const a = sat.phase + t * sat.speed;
    const depth = Math.sin(a); // >0 front, <0 behind
    if (front !== depth > 0) continue;
    const lx = Math.cos(a) * s * sat.rx;
    const ly = Math.sin(a) * s * sat.rx * sat.squash;
    const cosr = Math.cos(sat.rot), sinr = Math.sin(sat.rot);
    const x = cx + lx * cosr - ly * sinr;
    const y = cy + lx * sinr + ly * cosr;
    const scale = 0.72 + 0.45 * ((depth + 1) / 2);
    const r = s * sat.size * scale;
    ctx.save();
    ctx.globalAlpha = front ? 0.95 : 0.55;
    const g = ctx.createRadialGradient(x - r * 0.35, y - r * 0.4, r * 0.08, x, y, r * 1.2);
    g.addColorStop(0, palette.s1);
    g.addColorStop(0.45, palette.s2);
    g.addColorStop(1, palette.s3);
    ctx.fillStyle = g;
    ctx.shadowColor = 'rgba(70, 150, 240, 0.45)';
    ctx.shadowBlur = r * 0.9;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fill();
    ctx.shadowBlur = 0;
    ctx.fillStyle = 'rgba(255,255,255,0.75)';
    ctx.beginPath();
    ctx.arc(x - r * 0.34, y - r * 0.42, r * 0.22, 0, Math.PI * 2);
    ctx.fill();
    // Cleaning icon inside the glossy bubble (broom / bucket / sparkle).
    ctx.font = `${Math.round(r * 1.15)}px "Apple Color Emoji", "Segoe UI Emoji", sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(sat.icon, x, y + r * 0.06);
    ctx.restore();
  }
}

function drawRing(ctx, cx, cy, s, palette, rot, squash, radiusFactor, start, end, alpha, front) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.scale(1, squash);
  ctx.globalAlpha = alpha;
  ctx.strokeStyle = front ? palette.ring : palette.ringSoft;
  ctx.lineWidth = Math.max(1.6, s * (front ? 0.008 : 0.0055));
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.arc(0, 0, s * radiusFactor, start, end);
  ctx.stroke();
  ctx.restore();
}

/* --------------------------------- Events --------------------------------- */
function bindEvents() {
  if (els.rail) {
    els.rail.querySelectorAll('.rail-item').forEach((item) => {
      item.addEventListener('click', () => switchView(item.dataset.view));
    });
  }
  if (els.categoryTabs) {
    els.categoryTabs.querySelectorAll('.cat-tab').forEach((tab) => {
      tab.addEventListener('click', () => switchView(tab.dataset.tab));
    });
  }
  if (els.langToggle) {
    els.langToggle.querySelectorAll('.seg-btn').forEach((btn) => {
      btn.addEventListener('click', () => setLang(btn.dataset.lang));
    });
  }
  if (els.themeToggle) els.themeToggle.addEventListener('click', toggleTheme);
  if (els.rescanBtn) els.rescanBtn.addEventListener('click', () => rescan());
  if (els.cleanAllBtn) {
    els.cleanAllBtn.addEventListener('click', () => {
      const sum = selectedSummary();
      if (!sum.count) {
        showToast(t('toast.noSelection'), 'error');
        return;
      }
      openTrashConfirmModal(sum.ids, els.cleanAllBtn);
    });
  }
  if (els.emptyTrashBtn) els.emptyTrashBtn.addEventListener('click', openEmptyTrashModal);
  if (els.modalBackdrop) {
    els.modalBackdrop.addEventListener('click', (e) => {
      if (e.target === els.modalBackdrop) closeModal();
    });
  }
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && state.modalOpen) closeModal();
  });
  window.addEventListener('resize', () => {
    positionIndicators();
    scheduleOrbResize();
  });
  try {
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    state.reducedMotion = mq.matches;
    if (mq.addEventListener)
      mq.addEventListener('change', (ev) => {
        state.reducedMotion = ev.matches;
        if (ev.matches) {
          stopOrbLoop();
          if (orb) drawOrbFrame(performance.now());
        } else {
          startOrbLoop();
        }
      });
  } catch (_) {
    /* ignore */
  }
}

/* ---------------------------------- Init ---------------------------------- */
async function init() {
  els = {
    rail: document.getElementById('rail'),
    railIndicator: document.getElementById('railIndicator'),
    categoryTabs: document.getElementById('categoryTabs'),
    catThumb: document.getElementById('catThumb'),
    catCachesSize: document.getElementById('catCachesSize'),
    catLeftoversSize: document.getElementById('catLeftoversSize'),
    catDuplicatesSize: document.getElementById('catDuplicatesSize'),
    scanStatus: document.getElementById('scanStatus'),
    scanStatusText: document.getElementById('scanStatusText'),
    rescanBtn: document.getElementById('rescanBtn'),
    notices: document.getElementById('notices'),
    cardsColumn: document.getElementById('cardsColumn'),
    cards: document.getElementById('cards'),
    lockedSection: document.getElementById('lockedSection'),
    orbCanvas: document.getElementById('orbCanvas'),
    orbNumber: document.getElementById('orbNumber'),
    orbUnit: document.getElementById('orbUnit'),
    diskFree: document.getElementById('diskFree'),
    diskTotal: document.getElementById('diskTotal'),
    diskFill: document.getElementById('diskFill'),
    diskSub: document.getElementById('diskSub'),
    cleanAllBtn: document.getElementById('cleanAllBtn'),
    cleanAllLabel: document.getElementById('cleanAllLabel'),
    emptyTrashBtn: document.getElementById('emptyTrashBtn'),
    langToggle: document.getElementById('langToggle'),
    themeToggle: document.getElementById('themeToggle'),
    modalBackdrop: document.getElementById('modalBackdrop'),
    modal: document.getElementById('modal'),
    toastStack: document.getElementById('toastStack'),
  };

  try {
    const savedLang = new URLSearchParams(location.search).get('lang') || localStorage.getItem('mmac.lang');
    if (savedLang === 'en' || savedLang === 'fa') state.lang = savedLang;
  } catch (_) {
    /* ignore */
  }
  try {
    const savedTheme = localStorage.getItem('mmac.theme');
    if (savedTheme === 'light' || savedTheme === 'dark') state.theme = savedTheme;
  } catch (_) {
    /* ignore */
  }
  try {
    state.reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  } catch (_) {
    /* ignore */
  }

  // Inside the Tauri window the native macOS traffic lights are shown by the
  // overlay title bar, so hide the decorative ones used in browser previews.
  const inTauri = !!(window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function');
  if (inTauri) document.body.classList.add('in-tauri');

  applyLangStatic();
  applyTheme(false);
  bindEvents();
  setupOrb();
  // First launch: ask for a scan, select nothing, show no results yet.
  renderScanPrompt();
  renderCategorySizes();
  updateTotalsUI();
  updateActionAvailability();

  try {
    state.appInfo = await invoke('get_app_info');
  } catch (_) {
    /* optional */
  }
  requestAnimationFrame(() => {
    positionIndicators();
    scheduleOrbResize();
  });
}

document.addEventListener('DOMContentLoaded', init);
