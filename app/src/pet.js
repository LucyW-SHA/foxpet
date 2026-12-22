/* 赤狐桌宠 · 作者 Lucy · MIT
 * 运行时的前端。画面上只有狐狸，没有滑块、锚点之类的调试东西。
 * 参数都来自 assets_v1.0/manifest.json，调试用的预览页是 docs/fox-rig.html。
 */
(function () {
  'use strict';

  /* ---------- 视觉常量（锁定，来自 assets_v1.0/manifest.json） ---------- */
  var W = 1152, H = 1048, PAD = 48;
  var PIV = { tail: [960, 548], breath: [690, 862], sway: [620, 900] };
  var EYE_C = { x: 365 + PAD, y: 716 + PAD };
  var HL_RANGE = { x: 11, y: 12 };          // 黑眼内 ±15%~17%
  var BIG0 = { x: 406, y: 756 }, SMALL0 = { x: 421, y: 776 };
  var FAR = 320;                            // 远处保持最大注视方向
  var DT_FRAME = [0, 0.12, 0.24, 0.36, 0.50, 0.66];
  var BOUNCE = [0, -0.010, 0.006, -0.003, 0.0015, 0];
  var EYES = ['assets/eye-open.png', 'assets/eye-half.png', 'assets/eye-closed.png'];
  var EARS = ['assets/ear-f1.png', 'assets/ear-f2.png', 'assets/ear-f3.png',
              'assets/ear-f4.png', 'assets/ear-f5.png'];

  /* ---------- DOM ---------- */
  var root = document.getElementById('root');
  var elShadow = document.getElementById('L-shadow');
  var elBreath = document.getElementById('L-breath');
  var elSway = document.getElementById('L-sway');
  var elTail = document.getElementById('L-tail');
  var elHL = document.getElementById('L-hl');
  var earImg = document.getElementById('earImg');
  var eyeImg = document.getElementById('eyeImg');
  var hlBig = document.getElementById('hlBig');
  var hlSmall = document.getElementById('hlSmall');
  var hlSheen = document.getElementById('hlSheen');

  // 原点用百分比：层随窗口等比缩放时锚点自动跟随（不再依赖 innerWidth 做缩放）
  function ox(a) { return ((a[0] + PAD) / W * 100).toFixed(4) + '% ' + ((a[1] + PAD) / H * 100).toFixed(4) + '%'; }
  elTail.style.transformOrigin = ox(PIV.tail);
  elBreath.style.transformOrigin = ox(PIV.breath);
  elSway.style.transformOrigin = ox(PIV.sway);

  // 预热缓存，避免首次切帧闪白
  EYES.concat(EARS).forEach(function (s) { var i = new Image(); i.src = s; });

  /* ---------- 运行时配置（由 Tauri 托盘驱动） ---------- */
  var cfg = { quiet: false, opacity: 1.0, fps: 30, passthrough: false };
  var mode = 'idle';                       // idle | sleep
  var dragging = false;
  var fsHidden = false;

  /* ---------- 睡眠状态由 Rust 统一驱动 ---------- */
  function setSleep(on) {
    var want = on ? 'sleep' : 'idle';
    if (mode === want) return;
    mode = want;
    if (mode === 'idle') {
      setEye(0);
      blinkT = -1;
      nextBlink = 2 + Math.random() * 3;
      yawnT = -1;
    }
    restart();
  }

  /* ---------- 动画状态 ---------- */
  var t = 0, eyeState = 0;
  var duangT = -1, duangIdx = -1;
  var nextDuang = 12 + Math.random() * 12;
  var blinkT = -1, nextBlink = 2 + Math.random() * 3;
  var landT = -1;
  var YAWN_DUR = 1.1;
  var yawnT = -1;                           // 空闲过久：睡前一秒哈欠
  var tx = 0, ty = 0;                       // 注视目标偏移
  var sB = { x: 0, y: 0 }, sS = { x: 0, y: 0 }, sH = { x: 0, y: 0 };
  var hlOn = false;
  var tapT = 0;                             // 上次单击时间（双击判定）

  function setEye(k) { if (eyeState !== k) { eyeState = k; eyeImg.src = EYES[k]; } }
  function setEar(i) { if (duangIdx !== i) { duangIdx = i; earImg.src = EARS[i]; } }

  /* ---------- 尺寸 / 透明度 ---------- */
  function effOpacity() {
    var o = cfg.opacity;
    if (cfg.quiet) o = Math.min(o, 0.4);     // 安静模式自动降到 40%
    return Math.max(0.15, Math.min(1, o));
  }
  function applyOpacity() {
    if (fsHidden) { root.style.opacity = '0'; return; }
    root.style.opacity = String(effOpacity());
  }
  function fadeTo(v, ms) {
    root.style.transition = 'opacity ' + ms + 'ms linear';
    root.style.opacity = String(v);
    setTimeout(function () { root.style.transition = ''; applyOpacity(); }, ms + 40);
  }

  /* ---------- 注视：鼠标物理位置 → 眼内有限偏移 ---------- */
  function aimAt(dx, dy) {
    var d = Math.sqrt(dx * dx + dy * dy) || 1;
    var k = Math.min(1, d / FAR);
    tx = (dx / d) * HL_RANGE.x * k;
    ty = (dy / d) * HL_RANGE.y * k;
  }
  function lp(cur, tgt, k) { return cur + (tgt - cur) * k; }

  var T = window.__TAURI__ || {};
  var isTauri = !!(T.core && typeof T.core.invoke === 'function');
  var geo = { x: 0, y: 0, w: 1152, h: 1048, ok: false };

  function invoke(cmd, args) {
    try {
      if (isTauri) return T.core.invoke(cmd, args);
    } catch (e) {}
    return Promise.resolve(null);
  }

  /// 一次 IPC 取回光标 + 窗口几何（物理像素）
  function pollCursor() {
    if (!isTauri || document.hidden || fsHidden) return;
    invoke('pet_probe').then(function (p) {
      if (!p || !p.ww) return;
      geo = { x: p.wx, y: p.wy, w: p.ww, h: p.wh, ok: true };
      var sp = p.ww / W;                       // 物理px / 画布px
      aimAt(p.cx - (p.wx + EYE_C.x * sp), p.cy - (p.wy + EYE_C.y * sp));
    });
  }

  // 窗口尺寸变化时不需要重算缩放（层用百分比铺满），只刷新一次注视基准
  window.addEventListener('resize', pollCursor);

  /* ---------- 主循环 ---------- */
  var timer = null, last = 0;

  function targetFps() {
    if (mode === 'sleep') return 8;
    if (cfg.quiet) return 15;
    return cfg.fps === 15 ? 15 : 30;
  }
  function restart() {
    if (timer) { clearInterval(timer); timer = null; }
    if (document.hidden || fsHidden) return;
    var step = 1000 / targetFps();
    last = performance.now();
    timer = setInterval(function () {
      var now = performance.now();
      var dt = (now - last) / 1000;
      last = now;
      if (dt <= 0) return;
      step1(Math.min(0.25, dt));
    }, step);
  }

  function triggerDuang() {
    if (mode === 'sleep' || cfg.quiet) return;   // 安静模式关闭 duang
    if (duangT >= 0) return;                     // 同屏最多一个非循环动作
    duangT = 0;
  }

  function step1(dt) {
    t += dt;

    /* --- 耳朵 duang --- */
    var bounce = 0;
    if (duangT >= 0) {
      duangT += dt;
      var k = 0;
      while (k < DT_FRAME.length - 1 && duangT >= DT_FRAME[k + 1]) k++;
      setEar(Math.min(4, k));
      bounce = BOUNCE[Math.min(BOUNCE.length - 1, k)];
      if (duangT >= DT_FRAME[DT_FRAME.length - 1]) {
        duangT = -1; setEar(0); bounce = 0;
        nextDuang = 15 + Math.random() * 15;
      }
    } else if (mode === 'idle' && !cfg.quiet && !dragging) {
      nextDuang -= dt;
      if (nextDuang <= 0) triggerDuang();
    }

    /* --- 落地缓冲 --- */
    var land = 0;
    if (landT >= 0) {
      landT += dt;
      var p = landT / 0.30;
      if (p >= 1) { landT = -1; }
      else { land = -0.045 * Math.sin(Math.PI * p) * (1 - p * 0.35); }
    }

    /* --- 哈欠（空闲 ≥30 分钟，睡前一秒）--- */
    var yawn = 0;
    if (yawnT >= 0) {
      yawnT += dt;
      if (yawnT >= YAWN_DUR) { yawnT = -1; }
      else { yawn = Math.sin(Math.PI * (yawnT / YAWN_DUR)); }
    }

    /* --- 幅度（安静模式只留极轻呼吸 / 静帧） --- */
    var qBr = cfg.quiet ? 0.35 : 1, qSw = cfg.quiet ? 0.15 : 1, qTl = cfg.quiet ? 0.15 : 1;
    var brAmp = 0.012 * qBr;
    if (mode === 'sleep') brAmp *= 0.5;
    if (dragging) brAmp *= 0.4;

    var hz = mode === 'sleep' ? 0.5 : 1.35;
    var br = brAmp * (0.55 + 0.45 * Math.sin(t * hz)) + 0.03 * yawn;
    var sw = (mode === 'sleep' ? 0.1 : 0.4) * qSw * Math.sin(t * (mode === 'sleep' ? 0.3 : 1.0) + 0.6);
    var tl = (mode === 'sleep' ? 0.4 : 1.8) * qTl * Math.sin(t * (mode === 'sleep' ? 0.28 : 0.9));

    elBreath.style.transform = 'scaleY(' + ((1 + br) * (1 + bounce + land)).toFixed(5) + ')';
    elSway.style.transform = 'rotate(' + sw.toFixed(3) + 'deg)';
    elTail.style.transform = 'rotate(' + tl.toFixed(3) + 'deg)';
    elShadow.style.opacity = (0.95 - br * 1.2).toFixed(3);

    /* --- 眨眼（睡觉不眨，安静模式保留极轻眨眼） --- */
    if (mode === 'sleep') {
      setEye(2);
    } else if (blinkT < 0) {
      nextBlink -= dt;
      if (nextBlink <= 0) blinkT = 0;
    } else {
      blinkT += dt;
      var want = blinkT < 0.06 ? 1 : (blinkT < 0.13 ? 2 : (blinkT < 0.2 ? 1 : 0));
      setEye(want);
      if (blinkT >= 0.26) { blinkT = -1; nextBlink = 3 + Math.random() * 4.5; setEye(0); }
    }
    // 哈欠全程闭眼（幂等，覆盖上面的眨眼结果）
    if (yawnT >= 0) setEye(2);

    /* --- 眼神：三段阻尼，主光快 / 次光慢 / 暗部焦点最慢 --- */
    var gazeOn = eyeState === 0 && mode !== 'sleep' && !cfg.quiet;
    if (gazeOn !== hlOn) { hlOn = gazeOn; elHL.classList.toggle('on', gazeOn); }
    sB.x = lp(sB.x, tx, Math.min(1, dt * 11)); sB.y = lp(sB.y, ty, Math.min(1, dt * 11));
    sS.x = lp(sS.x, tx * 1.08, Math.min(1, dt * 6)); sS.y = lp(sS.y, ty * 1.08, Math.min(1, dt * 6));
    sH.x = lp(sH.x, tx * 0.75, Math.min(1, dt * 4)); sH.y = lp(sH.y, ty * 0.75, Math.min(1, dt * 4));
    hlBig.setAttribute('cx', (BIG0.x + sB.x).toFixed(2));
    hlBig.setAttribute('cy', (BIG0.y + sB.y).toFixed(2));
    hlSmall.setAttribute('cx', (SMALL0.x + sS.x).toFixed(2));
    hlSmall.setAttribute('cy', (SMALL0.y + sS.y).toFixed(2));
    hlSheen.setAttribute('cx', (EYE_C.x + sH.x).toFixed(2));
    hlSheen.setAttribute('cy', (EYE_C.y + sH.y).toFixed(2));
  }

  /* ---------- 交互：单击 duang / 双击睡觉 / 右键菜单 / 按住拖动 ----------
   * 关键：按下时「不」立刻启动系统拖动（native drag 会吃掉后续点击事件，
   * 导致双击永远凑不出来）。改为按下先记点击，移动超过 5px 才真的开始拖动。
   */
  var lastTap = 0;            // 上一次「点击」的时间
  var lastToggle = 0;         // 上一次 睡觉/唤醒 切换的时间（防重复触发）
  var press = null;           // {x, y, drag, asleep}

  root.addEventListener('pointerdown', function (e) {
    if (!isTauri) return;
    if (e.button !== 0) { invoke('pet_wake'); return; }
    var asleep = mode === 'sleep';
    if (asleep) invoke('pet_wake');           // 只有「点/拖狐狸」才唤醒（鼠标移动不唤醒手动睡）
    press = { x: e.clientX, y: e.clientY, drag: false, asleep: asleep };
    dragging = true;
    try { root.setPointerCapture(e.pointerId); } catch (err) {}
  });

  root.addEventListener('pointermove', function (e) {
    if (!press || press.drag || !isTauri) return;
    if (Math.abs(e.clientX - press.x) + Math.abs(e.clientY - press.y) > 5) {
      press.drag = true;
      invoke('begin_drag');                   // 真正开始拖动（系统接管）
    }
  });

  root.addEventListener('pointerup', function (e) {
    if (!press) return;
    var moved = press.drag, wasAsleep = press.asleep;
    press = null;
    if (moved) return;                        // 落地动画走 pet://drag-end
    dragging = false;
    if (wasAsleep) { lastTap = 0; return; }   // 睡着时这一下只负责叫醒
    var now = performance.now();
    if (now - lastTap < 320) {                // 双击 → 睡觉 / 唤醒
      lastTap = 0;
      lastToggle = now;
      invoke('pet_toggle_sleep');
      return;
    }
    lastTap = now;
    triggerDuang();
  });

  root.addEventListener('pointercancel', function () { press = null; dragging = false; });

  // 兜底：若系统仍派发了 dblclick（例如指针捕获被系统拖动打断），也走同一条状态通道
  root.addEventListener('dblclick', function (e) {
    e.preventDefault();
    if (!isTauri) return;
    var now = performance.now();
    if (now - lastToggle < 600) return;
    lastToggle = now;
    invoke('pet_toggle_sleep');
  });

  // 右键狐狸身体：原生菜单（隐藏/睡觉/安静/缩放/自启/退出）。透明区本来就不收事件。
  root.addEventListener('contextmenu', function (e) {
    e.preventDefault();
    if (isTauri) invoke('show_menu');
  });

  function onDragEnd(p) {
    dragging = false;
    press = null;
    var moved = !!(p && p.moved);
    if (moved) { landT = 0; return; }
    tapT = performance.now();
    triggerDuang();
  }

  document.addEventListener('contextmenu', function (e) { e.preventDefault(); });
  document.addEventListener('visibilitychange', function () {
    if (document.hidden) { if (timer) { clearInterval(timer); timer = null; } }
    else { pollCursor(); restart(); }
  });

  /* ---------- 与 Tauri 通信 ---------- */
  function applyConfig(c) {
    if (!c) return;
    if (typeof c.quiet === 'boolean') cfg.quiet = c.quiet;
    if (typeof c.opacity === 'number') cfg.opacity = c.opacity;
    if (typeof c.fps === 'number') cfg.fps = c.fps;
    if (typeof c.passthrough === 'boolean') cfg.passthrough = c.passthrough;
    if (cfg.quiet && mode !== 'sleep') { duangT = -1; setEar(0); setEye(0); }
    applyOpacity();
    if (typeof c.sleeping === 'boolean') setSleep(c.sleeping);
    restart();
  }

  if (isTauri) {
    var ev = T.event;
    if (ev && typeof ev.listen === 'function') {
      ev.listen('pet://config', function (e) { applyConfig(e.payload); });
      ev.listen('pet://drag-end', function (e) { onDragEnd(e.payload); });
      ev.listen('pet://sleep', function (e) {
        setSleep(!!(e.payload && e.payload.sleeping));
      });
      ev.listen('pet://yawn', function () {
        if (mode === 'sleep') return;          // 睡着了就不用再哈欠
        yawnT = 0;
        restart();
      });
      ev.listen('pet://hide', function (e) {
        var hidden = !!(e.payload && e.payload.hidden);
        if (hidden) { if (timer) { clearInterval(timer); timer = null; } }
        else { applyOpacity(); pollCursor(); restart(); }
      });
      ev.listen('pet://fs', function (e) {
        var active = !!(e.payload && e.payload.active);
        if (active === fsHidden) return;
        fsHidden = active;
        if (active) {
          if (timer) { clearInterval(timer); timer = null; }
          fadeTo(0, 300);                    // 0.3s 淡出
        } else {
          root.style.opacity = '0';
          root.style.transition = 'opacity 300ms linear';
          void root.offsetWidth;
          root.style.opacity = String(effOpacity());
          setTimeout(function () { root.style.transition = ''; }, 360);
          pollCursor(); restart();
        }
      });
    }
    invoke('get_config').then(applyConfig);
  }

  /* ---------- 自检钩子（仅 URL 参数，无 UI；不影响托盘/桌面逻辑） ---------- */
  var q = new URLSearchParams(location.search);
  var bg = q.get('bg');
  if (bg) {
    document.body.style.background = bg === 'dark' ? '#221F26'
      : (bg === 'light' ? '#F3EEE5' : 'repeating-conic-gradient(#EDEDED 0 25%,#FFF 0 50%) 0 0/26px 26px');
  }
  if (q.get('mode') === 'sleep') mode = 'sleep';
  if (q.get('quiet') === '1') cfg.quiet = true;
  var look = q.get('look');
  if (look) {
    var v = { ne: [1, -1], nw: [-1, -1], se: [1, 1], sw: [-1, 1], n: [0, -1], s: [0, 1],
              e: [1, 0], w: [-1, 0] }[look];
    if (v) {
      tx = v[0] * HL_RANGE.x; ty = v[1] * HL_RANGE.y;
      sB = { x: tx, y: ty }; sS = { x: tx, y: ty }; sH = { x: tx, y: ty };
    }
  }

  applyOpacity();
  if (q.has('freeze')) {
    // 截图用：固定步长推 60 帧后停住，保证可复现（关掉过渡动画，避免抓到中间帧）
    elHL.style.transition = 'none';
    root.style.transition = 'none';
    for (var i = 0; i < 60; i++) step1(1 / 30);
  } else {
    if (isTauri) { pollCursor(); setInterval(pollCursor, 60); }
    restart();
  }

  if (!isTauri) {
    window.addEventListener('mousemove', function (e) {
      var r = root.getBoundingClientRect();
      var ex = r.left + r.width * (EYE_C.x / W);
      var ey = r.top + r.height * (EYE_C.y / H);
      aimAt(e.clientX - ex, e.clientY - ey);
    });
    root.addEventListener('click', function () { if (performance.now() - tapT > 330) triggerDuang(); });
  }
})();
