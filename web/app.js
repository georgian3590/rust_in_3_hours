// Rust in 3 Hours: web app logic. Talks to the `rustcamp` server API.
(() => {
  const $ = (s, el = document) => el.querySelector(s);
  const $$ = (s, el = document) => [...el.querySelectorAll(s)];
  const esc = MD.esc;

  const BUDGET_MS = 3 * 60 * 60 * 1000;
  const PLAYGROUND = 'https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=';
  const STORE = 'rust3h.progress.v1';
  const THEME_STORE = 'rust3h.theme';
  const FONT_STORE = 'rust3h.fontScale';
  const FONT_MIN = 0.85;
  const FONT_MAX = 1.4;
  const FONT_STEP = 0.1;
  const ICON = { pass: '✓', fail: '✗', unknown: '○', running: '◌' };

  const progress = Object.assign(
    { lessonsDone: {}, quiz: {}, timer: { elapsed: 0, startedAt: null }, autoCheck: false, last: null },
    JSON.parse(localStorage.getItem(STORE) || '{}')
  );
  const save = () => localStorage.setItem(STORE, JSON.stringify(progress));

  const state = { lessons: [], exercises: [], byName: {}, current: null, autoTimer: null, autoBusy: false };
  const content = $('#content');

  async function api(path) {
    const r = await fetch(path, { cache: 'no-store' });
    const body = await r.json().catch(() => ({}));
    if (!r.ok) throw new Error(body.error || r.statusText);
    return body;
  }

  // ---------------- theme ----------------
  function initTheme() {
    const btn = $('#theme-btn');
    const mq = matchMedia('(prefers-color-scheme: light)');
    const applyTheme = (theme, persist = false) => {
      document.documentElement.dataset.theme = theme;
      if (btn) {
        btn.textContent = theme === 'dark' ? '☀️ Light' : '🌙 Dark';
        btn.setAttribute('aria-pressed', String(theme === 'light'));
      }
      if (persist) localStorage.setItem(THEME_STORE, theme);
    };
    const initial =
      document.documentElement.dataset.theme ||
      localStorage.getItem(THEME_STORE) ||
      (mq.matches ? 'light' : 'dark');
    applyTheme(initial, false);
    if (btn) {
      btn.onclick = () => {
        const next = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
        applyTheme(next, true);
      };
    }
    mq.addEventListener('change', (e) => {
      if (!localStorage.getItem(THEME_STORE)) applyTheme(e.matches ? 'light' : 'dark', false);
    });
  }

  // ---------------- font size ----------------
  function initFontSize() {
    const dec = $('#font-dec');
    const inc = $('#font-inc');
    let scale = parseFloat(localStorage.getItem(FONT_STORE));
    if (!Number.isFinite(scale)) scale = 1;

    const applyScale = (v, persist = false) => {
      scale = Math.round(Math.min(FONT_MAX, Math.max(FONT_MIN, v)) * 100) / 100;
      document.documentElement.style.setProperty('--font-scale', String(scale));
      if (dec) dec.disabled = scale <= FONT_MIN;
      if (inc) inc.disabled = scale >= FONT_MAX;
      if (persist) localStorage.setItem(FONT_STORE, String(scale));
    };

    applyScale(scale, false);
    if (dec) dec.onclick = () => applyScale(scale - FONT_STEP, true);
    if (inc) inc.onclick = () => applyScale(scale + FONT_STEP, true);
  }

  // ---------------- boot ----------------
  async function init() {
    initTheme();
    initFontSize();
    try {
      [state.lessons, state.exercises] = await Promise.all([api('/api/lessons'), api('/api/exercises')]);
    } catch (e) {
      content.innerHTML = `<div class="callout callout-warning"><div class="callout-title">Can't reach the course server</div>
        <p>Start it from the project folder with <code>cargo run</code>, then open
        <a href="http://localhost:7878">http://localhost:7878</a>.</p></div>`;
      return;
    }
    state.exercises.forEach((e) => (state.byName[e.name] = e));
    bindGlobal();
    initTimer();
    renderNav();
    updateStats();

    const fromHash = decodeURIComponent(location.hash.slice(1));
    const has = (id) => state.lessons.some((l) => l.id === id);
    openLesson(has(fromHash) ? fromHash : has(progress.last) ? progress.last : state.lessons[0]?.id);

    $('#auto-check').checked = !!progress.autoCheck;
    if (progress.autoCheck) startAuto();

    // Warm up statuses in the background so the sidebar shows real progress.
    setTimeout(() => checkMany(state.exercises.map((e) => e.name), { quiet: true }), 400);
  }

  const exFor = (id) => state.exercises.filter((e) => e.module === id);
  const lessonIndex = (id) => state.lessons.findIndex((l) => l.id === id);

  // ---------------- sidebar ----------------
  function renderNav() {
    $('#lesson-nav').innerHTML = state.lessons
      .map((l, idx) => {
        const exs = exFor(l.id);
        const pass = exs.filter((e) => e.status === 'pass').length;
        const done = !!progress.lessonsDone[l.id];
        const allPass = exs.length > 0 && pass === exs.length;
        return `<a href="#${esc(l.id)}" class="nav-item${state.current === l.id ? ' active' : ''}${done ? ' done' : ''}">
          <span class="nav-num">${done ? '✓' : String(idx).padStart(2, '0')}</span>
          <span class="nav-title">${esc(l.title)}</span>
          <span class="nav-meta">${l.minutes ? l.minutes + 'm' : ''}${
            exs.length ? `<span class="pill${allPass ? ' ok' : ''}">${pass}/${exs.length}</span>` : ''
          }</span></a>`;
      })
      .join('');
  }

  function updateStats() {
    const total = state.exercises.length;
    const pass = state.exercises.filter((e) => e.status === 'pass').length;
    const lessonsTotal = state.lessons.length;
    const lessonsDone = state.lessons.filter((l) => progress.lessonsDone[l.id]).length;
    $('#ex-count').textContent = `${pass}/${total}`;
    $('#ex-bar').style.width = total ? `${(100 * pass) / total}%` : '0';
    $('#lesson-count').textContent = `${lessonsDone}/${lessonsTotal}`;
    $('#lesson-bar').style.width = lessonsTotal ? `${(100 * lessonsDone) / lessonsTotal}%` : '0';
  }

  // ---------------- timer ----------------
  function elapsed() {
    const t = progress.timer;
    return t.elapsed + (t.startedAt ? Date.now() - t.startedAt : 0);
  }
  function fmt(ms) {
    const s = Math.floor(ms / 1000);
    return `${Math.floor(s / 3600)}:${String(Math.floor((s % 3600) / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
  }
  function paintTimer() {
    const ms = elapsed();
    $('#timer-display').textContent = fmt(ms);
    $('#timer-btn').textContent = progress.timer.startedAt ? '❚❚ Pause' : ms ? '▶ Resume' : '▶ Start';
    $('#timer-bar').style.width = `${Math.min(100, (100 * ms) / BUDGET_MS)}%`;
    $('#timer').classList.toggle('over', ms > BUDGET_MS);
  }
  function initTimer() {
    $('#timer-btn').onclick = () => {
      const t = progress.timer;
      if (t.startedAt) {
        t.elapsed += Date.now() - t.startedAt;
        t.startedAt = null;
      } else t.startedAt = Date.now();
      save();
      paintTimer();
    };
    $('#timer-reset').onclick = () => {
      if (!confirm('Reset the 3-hour timer?')) return;
      progress.timer = { elapsed: 0, startedAt: null };
      save();
      paintTimer();
    };
    paintTimer();
    setInterval(paintTimer, 1000);
  }

  // ---------------- lessons ----------------
  async function openLesson(id) {
    if (!id) return;
    const idx = lessonIndex(id);
    const lesson = state.lessons[idx];
    state.current = id;
    progress.last = id;
    save();
    if (decodeURIComponent(location.hash.slice(1)) !== id) history.replaceState(null, '', '#' + id);

    let src;
    try {
      const r = await fetch(`/lessons/${encodeURIComponent(id)}.md`, { cache: 'no-store' });
      src = r.ok ? await r.text() : `# Missing lesson\n\nCould not load \`lessons/${id}.md\`.`;
    } catch {
      src = '# Offline\n\nThe course server stopped. Restart it with `cargo run`.';
    }
    if (state.current !== id) return; // user navigated away meanwhile

    const html = MD.render(src, { lesson: id });
    content.innerHTML =
      `<div class="lesson-meta"><span>Lesson ${idx} of ${state.lessons.length - 1}</span>` +
      (lesson.minutes ? `<span>⏱ ~${lesson.minutes} min</span>` : '') +
      (exFor(id).length ? `<a href="#" data-act="goto-ex">🛠 ${exFor(id).length} exercises ↓</a>` : '') +
      `</div>${html}${exercisesSection(id)}${lessonFooter(idx)}`;
    $('#crumb').innerHTML = `<span class="muted">${String(idx).padStart(2, '0')}</span> ${esc(lesson.title)}`;
    restoreQuizzes();
    renderToc();
    renderNav();
    $('#main').scrollTo({ top: 0 });
    window.scrollTo({ top: 0 });
    document.body.classList.remove('nav-open');
  }

  function exercisesSection(id) {
    const exs = exFor(id);
    if (!exs.length) return '';
    return `<section class="exercises">
      <h2 id="exercises">🛠 Exercises</h2>
      <p class="muted">Open each file in your editor and make its tests pass. Press <b>Check</b>, turn on
      <b>Auto-check on save</b>, or run <code>cargo run -- watch</code> in a terminal for instant feedback.</p>
      ${exs.map(exCard).join('')}
      <div class="ex-bulk"><button data-act="check-lesson" class="ghost">Check all ${exs.length} in this lesson</button></div>
    </section>`;
  }

  function exCard(e) {
    return `<div class="ex-card status-${e.status}" id="ex-${esc(e.name)}" data-name="${esc(e.name)}">
      <div class="ex-head">
        <span class="ex-status" title="${e.status}">${ICON[e.status] || '○'}</span>
        <div class="ex-titles">
          <div class="ex-name">${esc(e.name)} <span class="ex-title">${esc(e.title)}</span></div>
          <code class="ex-path" data-act="copy-path" title="Click to copy path">${esc(e.path)}</code>
        </div>
      </div>
      <div class="ex-actions">
        <button class="primary" data-act="check">▶ Check</button>
        <button data-act="source">📄 Instructions &amp; code</button>
        <button data-act="hint">💡 Hint</button>
        <button data-act="solution">🔑 Solution</button>
        <button data-act="copy-cmd" class="ghost mono" title="Copy terminal command">$ cargo run -- run ${esc(e.name)}</button>
      </div>
      <pre class="ex-output" hidden></pre>
    </div>`;
  }

  function lessonFooter(idx) {
    const prev = state.lessons[idx - 1];
    const next = state.lessons[idx + 1];
    const id = state.lessons[idx].id;
    const done = !!progress.lessonsDone[id];
    return `<div class="lesson-foot">
      ${prev ? `<a class="nav-btn" href="#${esc(prev.id)}">← ${esc(prev.title)}</a>` : '<span></span>'}
      <button data-act="complete" class="${done ? 'done' : 'primary'}">${done ? '✓ Completed' : 'Mark complete & continue'}</button>
      ${next ? `<a class="nav-btn next" href="#${esc(next.id)}">${esc(next.title)} →</a>` : '<span></span>'}
    </div>`;
  }

  function renderToc() {
    const heads = $$('#content h2');
    $('#toc').innerHTML = heads.length
      ? `<div class="toc-title">On this page</div>` +
        heads.map((h) => `<a href="#" data-act="toc" data-target="${esc(h.id)}">${h.textContent}</a>`).join('')
      : '';
  }

  // ---------------- quizzes ----------------
  function answerQuiz(quiz, idx, animate) {
    const opts = $$('.quiz-opt', quiz);
    const chosen = opts[idx];
    if (!chosen) return;
    opts.forEach((o) => {
      o.disabled = true;
      if (o.dataset.ok === '1') o.classList.add('correct');
    });
    if (chosen.dataset.ok !== '1') chosen.classList.add('wrong');
    quiz.classList.add(chosen.dataset.ok === '1' ? 'right' : 'missed');
    $('.quiz-exp', quiz).hidden = false;
    if (animate) quiz.classList.add('pop');
  }
  function restoreQuizzes() {
    $$('.quiz').forEach((q) => {
      const a = progress.quiz[q.dataset.key];
      if (a !== undefined) answerQuiz(q, a, false);
    });
  }

  // ---------------- exercises ----------------
  function setCard(name, status) {
    const card = document.getElementById('ex-' + name);
    if (!card) return;
    card.className = `ex-card status-${status}`;
    $('.ex-status', card).textContent = ICON[status] || '○';
    $('.ex-status', card).title = status;
  }

  async function checkOne(name, { reveal = false, quiet = false } = {}) {
    const ex = state.byName[name];
    if (!ex) return;
    const prev = ex.status;
    setCard(name, 'running');
    try {
      const r = await api('/api/check?name=' + encodeURIComponent(name));
      ex.status = r.status;
      setCard(name, r.status);
      const card = document.getElementById('ex-' + name);
      if (card) {
        const out = $('.ex-output', card);
        out.innerHTML = MD.colorOutput(r.output || '(no output)');
        if (reveal || (prev !== 'unknown' && prev !== r.status)) out.hidden = false;
      }
      if (!quiet && prev !== 'pass' && r.status === 'pass') celebrate(name);
      updateStats();
      renderNav();
      return r;
    } catch (e) {
      setCard(name, prev);
      if (!quiet) toast('Check failed: ' + e.message, 'bad');
    }
  }

  async function checkMany(names, opts = {}) {
    const queue = [...names];
    let done = 0;
    const worker = async () => {
      while (queue.length) {
        await checkOne(queue.shift(), opts);
        done++;
        if (opts.progress) toast(`Checked ${done}/${names.length}…`);
      }
    };
    await Promise.all(Array.from({ length: 3 }, worker));
  }

  function celebrate(name) {
    const exs = exFor(state.byName[name].module);
    const all = exs.every((e) => e.status === 'pass');
    toast(all && exs.length > 1 ? `🎉 ${name} passed. Every exercise in this lesson is done!` : `🎉 ${name} passed!`, 'good');
  }

  function startAuto() {
    stopAuto();
    state.autoTimer = setInterval(async () => {
      if (state.autoBusy || document.hidden) return;
      state.autoBusy = true;
      try {
        await checkMany(exFor(state.current).map((e) => e.name));
      } finally {
        state.autoBusy = false;
      }
    }, 2500);
  }
  function stopAuto() {
    clearInterval(state.autoTimer);
    state.autoTimer = null;
  }

  // ---------------- modal & toast ----------------
  function showModal(title, html) {
    $('#modal-title').textContent = title;
    $('#modal-body').innerHTML = html;
    $('#modal').hidden = false;
  }
  function hideModal() {
    $('#modal').hidden = true;
  }
  let toastTimer;
  function toast(msg, kind = '') {
    const t = $('#toast');
    t.textContent = msg;
    t.className = `show ${kind}`;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (t.className = ''), 2600);
  }
  async function copy(text) {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      ta.remove();
    }
    toast('Copied to clipboard');
  }

  // ---------------- events ----------------
  function bindGlobal() {
    window.addEventListener('hashchange', () => {
      const id = decodeURIComponent(location.hash.slice(1));
      if (id !== state.current && lessonIndex(id) >= 0) openLesson(id);
    });

    $('#auto-check').addEventListener('change', (e) => {
      progress.autoCheck = e.target.checked;
      save();
      progress.autoCheck ? startAuto() : stopAuto();
      toast(progress.autoCheck ? 'Auto-check on: just save your file' : 'Auto-check off');
    });
    $('#check-all').onclick = () => checkMany(state.exercises.map((e) => e.name), { progress: true });
    $('#menu-btn').onclick = () => document.body.classList.toggle('nav-open');
    $('#modal-close').onclick = hideModal;
    $('#modal').addEventListener('click', (e) => e.target.id === 'modal' && hideModal());

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') return hideModal();
      if (e.target.closest('input, textarea') || e.metaKey || e.ctrlKey || e.altKey || !$('#modal').hidden) return;
      const idx = lessonIndex(state.current);
      if (e.key === 'ArrowRight' && state.lessons[idx + 1]) openLesson(state.lessons[idx + 1].id);
      if (e.key === 'ArrowLeft' && state.lessons[idx - 1]) openLesson(state.lessons[idx - 1].id);
    });

    document.addEventListener('click', async (ev) => {
      const opt = ev.target.closest('.quiz-opt');
      if (opt && !opt.disabled) {
        const quiz = opt.closest('.quiz');
        progress.quiz[quiz.dataset.key] = +opt.dataset.idx;
        save();
        answerQuiz(quiz, +opt.dataset.idx, true);
        return;
      }
      const btn = ev.target.closest('[data-act]');
      if (!btn) return;
      const act = btn.dataset.act;
      const name = btn.closest('.ex-card')?.dataset.name;
      const ex = name && state.byName[name];
      try {
        switch (act) {
          case 'copy':
            copy($('code', btn.closest('.code')).textContent);
            break;
          case 'play':
            window.open(PLAYGROUND + encodeURIComponent($('code', btn.closest('.code')).textContent), '_blank', 'noopener');
            break;
          case 'toc':
          case 'goto-ex': {
            ev.preventDefault();
            const target = document.getElementById(act === 'toc' ? btn.dataset.target : 'exercises');
            target?.scrollIntoView({ behavior: 'smooth', block: 'start' });
            break;
          }
          case 'check':
            await checkOne(name, { reveal: true });
            break;
          case 'check-lesson':
            await checkMany(exFor(state.current).map((e) => e.name), { reveal: true });
            break;
          case 'hint': {
            const h = await api('/api/hint?name=' + encodeURIComponent(name));
            showModal(`💡 Hint: ${name}`, MD.render(h.hint || 'No hint for this one. Read the test names and assertions carefully!'));
            break;
          }
          case 'source': {
            const s = await api('/api/source?name=' + encodeURIComponent(name));
            showModal(
              `📄 ${ex.path}`,
              `<p class="muted">Read-only preview. Edit the file in your own editor, then press Check.</p>` + MD.codeBlock(s.source, 'rust')
            );
            break;
          }
          case 'solution': {
            if (!confirm(`Peek at the reference solution for ${name}?\n\nYou learn far more by struggling for 5 more minutes first. 😉`)) return;
            const s = await api('/api/solution?name=' + encodeURIComponent(name));
            showModal(`🔑 Solution: ${name}`, MD.codeBlock(s.source, 'rust'));
            break;
          }
          case 'copy-cmd':
            copy(`cargo run -- run ${name}`);
            break;
          case 'copy-path':
            copy(ex.path);
            break;
          case 'complete': {
            const id = state.current;
            const wasDone = !!progress.lessonsDone[id];
            progress.lessonsDone[id] = !wasDone;
            if (wasDone) delete progress.lessonsDone[id];
            save();
            updateStats();
            const idx = lessonIndex(id);
            if (!wasDone && state.lessons[idx + 1]) {
              toast('Lesson complete ✓');
              openLesson(state.lessons[idx + 1].id);
            } else {
              renderNav();
              $('.lesson-foot').outerHTML = lessonFooter(idx);
            }
            break;
          }
        }
      } catch (e) {
        toast(e.message, 'bad');
      }
    });
  }

  init();
})();
