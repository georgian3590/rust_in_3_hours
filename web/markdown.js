// Minimal Markdown renderer + Rust syntax highlighter (no dependencies).
// Supports: headings, paragraphs, lists, tables, fenced code, callouts
// (> [!TIP] etc.), blockquotes, hr, inline code/bold/italic/links, and
// ```quiz blocks for interactive concept checks.
(() => {
  const esc = (s) =>
    String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

  // ---------- syntax highlighting ----------
  const KW =
    'as|async|await|break|const|continue|crate|dyn|else|enum|extern|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|Self|static|struct|super|trait|true|type|unsafe|use|where|while|yield';
  const RUST = new RegExp(
    [
      String.raw`(\/\/[^\n]*|\/\*[\s\S]*?\*\/)`, // 1 comment
      String.raw`(b?r(#*)"[\s\S]*?"\3|b?"(?:\\[\s\S]|[^"\\])*")`, // 2 string (3 = raw hashes)
      String.raw`(b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\n])')`, // 4 char
      String.raw`('[a-zA-Z_][a-zA-Z0-9_]*)`, // 5 lifetime
      String.raw`(#!?\[[^\]\n]*\])`, // 6 attribute
      String.raw`(\b[a-z_][a-zA-Z0-9_]*!)`, // 7 macro
      String.raw`(\b(?:${KW})\b)`, // 8 keyword
      String.raw`(\b(?:0x[0-9a-fA-F_]+|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)(?:[iu](?:8|16|32|64|128|size)|f32|f64)?\b)`, // 9 number
      String.raw`(\b[A-Z][a-zA-Z0-9_]*\b)`, // 10 type
      String.raw`(\b[a-z_][a-zA-Z0-9_]*(?=\s*\())`, // 11 fn call
    ].join('|'),
    'g'
  );

  function hlRust(code) {
    let out = '';
    let last = 0;
    code.replace(RUST, (m, com, str, _h, chr, lt, attr, mac, kw, num, ty, fn, off) => {
      out += esc(code.slice(last, off));
      const cls = com ? 'com' : str ? 'str' : chr ? 'str' : lt ? 'lt' : attr ? 'attr' : mac ? 'mac' : kw ? 'kw' : num ? 'num' : ty ? 'ty' : 'fn';
      out += `<span class="t-${cls}">${esc(m)}</span>`;
      last = off + m.length;
      return m;
    });
    return out + esc(code.slice(last));
  }

  function hlSimple(code, lang) {
    const commentRe = lang === 'toml' || lang === 'bash' || lang === 'sh' || lang === 'shell' ? /^(\s*#.*)$/ : null;
    return code
      .split('\n')
      .map((line) => {
        if (commentRe && commentRe.test(line)) return `<span class="t-com">${esc(line)}</span>`;
        if ((lang === 'bash' || lang === 'sh' || lang === 'shell') && line.startsWith('$ '))
          return `<span class="t-prompt">$ </span>${esc(line.slice(2))}`;
        if (lang === 'toml' && /^\s*\[.*\]\s*$/.test(line)) return `<span class="t-ty">${esc(line)}</span>`;
        return esc(line);
      })
      .join('\n');
  }

  function highlight(code, lang) {
    lang = (lang || '').toLowerCase();
    return lang === 'rust' || lang === 'rs' ? hlRust(code) : hlSimple(code, lang);
  }

  // Colourise compiler / test-runner output.
  function colorOutput(text) {
    return String(text || '')
      .split('\n')
      .map((l) => {
        const e = esc(l);
        if (/^error(\[E\d+\])?:/.test(l)) return `<span class="o-err">${e}</span>`;
        if (/^warning:/.test(l)) return `<span class="o-warn">${e}</span>`;
        if (/^\s*-->/.test(l)) return `<span class="o-loc">${e}</span>`;
        if (/^\s*=\s*(help|note):/.test(l) || /^help:/.test(l)) return `<span class="o-help">${e}</span>`;
        if (/test result: ok/.test(l) || /\.\.\. ok$/.test(l)) return `<span class="o-ok">${e}</span>`;
        if (/FAILED|panicked|test result: FAILED|⏱/.test(l)) return `<span class="o-err">${e}</span>`;
        return e;
      })
      .join('\n');
  }

  // ---------- inline ----------
  function inline(s) {
    const codes = [];
    s = s.replace(/`([^`]+)`/g, (_, c) => {
      codes.push(c);
      return `\u0000${codes.length - 1}\u0000`;
    });
    s = esc(s);
    s = s
      .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
      .replace(/(^|[^*\w])\*([^*\s][^*]*?)\*(?!\w)/g, '$1<em>$2</em>')
      .replace(/~~([^~]+)~~/g, '<del>$1</del>')
      .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, t, href) => {
        const internal = href.startsWith('#');
        return `<a href="${href}"${internal ? '' : ' target="_blank" rel="noopener"'}>${t}</a>`;
      });
    return s.replace(/\u0000(\d+)\u0000/g, (_, n) => `<code>${esc(codes[+n])}</code>`);
  }

  const slug = (t) =>
    t.toLowerCase().replace(/`/g, '').replace(/<[^>]+>/g, '').replace(/[^\w]+/g, '-').replace(/^-+|-+$/g, '');

  const CALLOUT = {
    note: 'ℹ️ Note',
    tip: '💡 Tip',
    important: '❗ Important',
    warning: '⚠️ Gotcha',
    caution: '🛑 Caution',
    expert: '🧠 Expert insight',
    compare: '🔁 Coming from other languages',
    try: '🧪 Try it',
  };

  function codeBlock(code, lang) {
    const l = (lang || 'text').toLowerCase();
    const runnable = (l === 'rust' || l === 'rs') && /\bfn main\s*\(/.test(code);
    return (
      `<div class="code"><div class="code-bar"><span class="code-lang">${esc(l)}</span><span class="code-actions">` +
      (runnable ? `<button data-act="play" title="Open in the official Rust Playground">▶ Playground</button>` : '') +
      `<button data-act="copy">Copy</button></span></div><pre><code class="lang-${esc(l)}">${highlight(code, l)}</code></pre></div>`
    );
  }

  function renderQuiz(lines, opts) {
    const groups = [];
    let cur = null;
    for (const raw of lines) {
      const l = raw.trimEnd();
      if (l.startsWith('? ')) {
        cur = { q: l.slice(2), opts: [], exp: [] };
        groups.push(cur);
      } else if (!cur) continue;
      else if (/^[-+] /.test(l)) cur.opts.push({ text: l.slice(2), ok: l[0] === '+' });
      else if (l.startsWith('>')) cur.exp.push(l.replace(/^>\s?/, ''));
      else if (l.trim() && cur.opts.length === 0) cur.q += ' ' + l.trim();
    }
    return groups
      .map((g) => {
        const key = `${opts.lesson || 'x'}:${opts.counter.n++}`;
        return (
          `<div class="quiz" data-key="${esc(key)}"><div class="quiz-tag">Quick check</div>` +
          `<div class="quiz-q">${inline(g.q)}</div><div class="quiz-opts">` +
          g.opts.map((o, k) => `<button class="quiz-opt" data-ok="${o.ok ? 1 : 0}" data-idx="${k}">${inline(o.text)}</button>`).join('') +
          `</div><div class="quiz-exp" hidden>${inline(g.exp.join(' '))}</div></div>`
        );
      })
      .join('');
  }

  const splitRow = (l) =>
    l
      .trim()
      .replace(/\\\|/g, '\u0001')
      .replace(/^\|/, '')
      .replace(/\|$/, '')
      .split('|')
      .map((c) => c.trim().replace(/\u0001/g, '|'));

  function render(src, opts = {}) {
    opts.counter = opts.counter || { n: 0 };
    const lines = String(src).replace(/\r\n?/g, '\n').split('\n');
    const out = [];
    const isBlockStart = (l) => /^(```|#{1,6}\s|>|\s*[-*+]\s|\s*\d+[.)]\s|\||(-{3,}|\*{3,})\s*$|<!--)/.test(l);
    let i = 0;
    while (i < lines.length) {
      const line = lines[i];
      let m;
      if (!line.trim()) {
        i++;
        continue;
      }
      if ((m = line.match(/^```\s*([\w+#-]*)/))) {
        const lang = m[1].toLowerCase();
        const buf = [];
        i++;
        while (i < lines.length && !/^```\s*$/.test(lines[i])) buf.push(lines[i++]);
        i++;
        out.push(lang === 'quiz' ? renderQuiz(buf, opts) : codeBlock(buf.join('\n'), lang));
        continue;
      }
      if (line.trimStart().startsWith('<!--')) {
        while (i < lines.length && !lines[i].includes('-->')) i++;
        i++;
        continue;
      }
      if ((m = line.match(/^(#{1,6})\s+(.*)$/))) {
        const lvl = m[1].length;
        const text = m[2].trim();
        out.push(`<h${lvl} id="${slug(text)}">${inline(text)}</h${lvl}>`);
        i++;
        continue;
      }
      if (/^(-{3,}|\*{3,})\s*$/.test(line)) {
        out.push('<hr>');
        i++;
        continue;
      }
      if (line.startsWith('>')) {
        const buf = [];
        while (i < lines.length && lines[i].startsWith('>')) buf.push(lines[i++].replace(/^>\s?/, ''));
        const km = buf[0].match(/^\[!(\w+)\]\s*(.*)$/);
        let kind = null;
        let title = null;
        if (km) {
          kind = km[1].toLowerCase();
          title = km[2] ? inline(km[2]) : CALLOUT[kind] || kind;
          buf.shift();
        }
        const inner = render(buf.join('\n'), opts);
        out.push(
          kind
            ? `<div class="callout callout-${esc(kind)}"><div class="callout-title">${title}</div>${inner}</div>`
            : `<blockquote>${inner}</blockquote>`
        );
        continue;
      }
      if (/^\s*[-*+]\s+/.test(line) || /^\s*\d+[.)]\s+/.test(line)) {
        const ordered = /^\s*\d+[.)]\s+/.test(line);
        const itemRe = ordered ? /^\s*\d+[.)]\s+(.*)$/ : /^\s*[-*+]\s+(.*)$/;
        const items = [];
        while (i < lines.length) {
          const l = lines[i];
          const mm = l.match(itemRe);
          if (mm) {
            items.push([mm[1]]);
            i++;
          } else if (items.length && /^\s{2,}\S/.test(l) && !/^\s*```/.test(l)) {
            items[items.length - 1].push(l.trim());
            i++;
          } else break;
        }
        const tag = ordered ? 'ol' : 'ul';
        out.push(`<${tag}>${items.map((it) => `<li>${inline(it.join(' '))}</li>`).join('')}</${tag}>`);
        continue;
      }
      if (line.trimStart().startsWith('|') && i + 1 < lines.length && /^\s*\|?\s*:?-{2,}/.test(lines[i + 1])) {
        const head = splitRow(line);
        const aligns = splitRow(lines[i + 1]).map((c) => (/^:-+:$/.test(c) ? 'center' : /-+:$/.test(c) ? 'right' : ''));
        i += 2;
        const rows = [];
        while (i < lines.length && lines[i].trimStart().startsWith('|')) rows.push(splitRow(lines[i++]));
        const td = (c, k, t) => `<${t}${aligns[k] ? ` style="text-align:${aligns[k]}"` : ''}>${inline(c)}</${t}>`;
        out.push(
          `<div class="table-wrap"><table><thead><tr>${head.map((c, k) => td(c, k, 'th')).join('')}</tr></thead><tbody>` +
            rows.map((r) => `<tr>${r.map((c, k) => td(c, k, 'td')).join('')}</tr>`).join('') +
            `</tbody></table></div>`
        );
        continue;
      }
      const buf = [line];
      i++;
      while (i < lines.length && lines[i].trim() && !isBlockStart(lines[i])) buf.push(lines[i++]);
      out.push(`<p>${inline(buf.join(' '))}</p>`);
    }
    return out.join('\n');
  }

  window.MD = { render, highlight, codeBlock, colorOutput, inline, esc };
})();
