(function () {
  var REPO = "Hoax017/claude-multi-launcher";
  var SUPPORTED = ["en", "zh", "hi", "es", "fr", "ar", "bn", "pt", "ru", "ur"];
  var RTL = { ar: true, ur: true };
  var DICT = window.I18N || {};

  // English is the page's own markup: capture it so switching back needs no reload.
  var EN = {};
  document.querySelectorAll("[data-i18n]").forEach(function (el) {
    EN[el.getAttribute("data-i18n")] = el.innerHTML;
  });
  document.querySelectorAll("[data-i18n-content]").forEach(function (el) {
    EN[el.getAttribute("data-i18n-content")] = el.getAttribute("content");
  });
  document.querySelectorAll("[data-i18n-alt]").forEach(function (el) {
    EN[el.getAttribute("data-i18n-alt")] = el.getAttribute("alt");
  });
  document.querySelectorAll("[data-i18n-aria]").forEach(function (el) {
    EN[el.getAttribute("data-i18n-aria")] = el.getAttribute("aria-label");
  });
  // Strings built from script (not present in the markup).
  var EN_JS = {
    "js.dlWin": "Download for Windows",
    "js.dlMac": "Download for macOS",
    "js.dlLinux": "Download for Linux",
    "js.alsoFor": "Free · also for {a} and {b}",
    "js.both": "Free · Windows, macOS and Linux",
    "js.version": "Version {v}",
    "js.published": "released {d}",
    "js.notes": "release notes",
    "js.allReleases": "all releases"
  };

  var lang = document.documentElement.lang || "en";
  var release = null;

  function t(key) {
    var d = DICT[lang];
    if (d && d[key] != null) return d[key];
    if (EN[key] != null) return EN[key];
    return EN_JS[key] != null ? EN_JS[key] : key;
  }
  function fmt(s, vars) {
    return s.replace(/\{(\w+)\}/g, function (_, k) { return vars[k]; });
  }

  function detectOS() {
    var p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
    var ua = navigator.userAgent || "";
    if (/iphone|ipad|android/i.test(ua)) return null;
    if (/win/i.test(p) || /windows/i.test(ua)) return "windows";
    if (/mac/i.test(p) || /mac os x/i.test(ua)) return "mac";
    if (/linux|x11/i.test(p) || /linux|x11/i.test(ua)) return /cros/i.test(ua) ? null : "linux";
    return null;
  }
  var os = detectOS();
  var OS_NAMES = { windows: "Windows", mac: "macOS", linux: "Linux" };
  var OS_LABEL_KEYS = { windows: "js.dlWin", mac: "js.dlMac", linux: "js.dlLinux" };

  function renderDynamic() {
    if (os) {
      document.querySelectorAll(".js-dl-primary-label").forEach(function (el) {
        el.textContent = t(OS_LABEL_KEYS[os]);
      });
      var others = Object.keys(OS_NAMES).filter(function (k) { return k !== os; }).map(function (k) {
        return '<a href="#download">' + OS_NAMES[k] + "</a>";
      });
      document.querySelector(".js-dl-other").innerHTML = fmt(t("js.alsoFor"), { a: others[0], b: others[1] });
    } else {
      document.querySelector(".js-dl-other").textContent = t("js.both");
    }
    if (release) {
      var parts = [fmt(t("js.version"), { v: release.tag_name.replace(/^v/, "") })];
      if (release.published_at) {
        parts.push(fmt(t("js.published"), { d: new Date(release.published_at).toLocaleDateString(lang) }));
      }
      parts.push('<a href="' + release.html_url + '">' + t("js.notes") + "</a>");
      parts.push('<a href="https://github.com/' + REPO + '/releases">' + t("js.allReleases") + "</a>");
      document.querySelector(".js-version").innerHTML = parts.join(" · ");
    }
  }

  function applyLang(next) {
    if (SUPPORTED.indexOf(next) < 0) next = "en";
    lang = next;
    var root = document.documentElement;
    root.lang = next;
    root.dir = RTL[next] ? "rtl" : "ltr";
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      el.innerHTML = t(el.getAttribute("data-i18n"));
    });
    document.querySelectorAll("[data-i18n-content]").forEach(function (el) {
      el.setAttribute("content", t(el.getAttribute("data-i18n-content")));
    });
    document.querySelectorAll("[data-i18n-alt]").forEach(function (el) {
      el.setAttribute("alt", t(el.getAttribute("data-i18n-alt")));
    });
    document.querySelectorAll("[data-i18n-aria]").forEach(function (el) {
      el.setAttribute("aria-label", t(el.getAttribute("data-i18n-aria")));
    });
    // Screenshots live in screenshots/<lang>/; fall back to English when a language has none.
    document.querySelectorAll("img[data-shot]").forEach(function (img) {
      var fallback = "screenshots/en/" + img.getAttribute("data-shot") + ".webp";
      var target = "screenshots/" + next + "/" + img.getAttribute("data-shot") + ".webp";
      if (img.getAttribute("src") === target) return;
      img.onerror = function () { img.onerror = null; img.src = fallback; };
      img.src = target;
    });
    document.getElementById("lang-select").value = next;
    renderDynamic();
    root.style.visibility = "";
  }

  document.getElementById("lang-select").addEventListener("change", function (e) {
    try { localStorage.setItem("lang", e.target.value); } catch (err) {}
    applyLang(e.target.value);
  });

  if (os) {
    var card = document.querySelector('.platform[data-os="' + os + '"]');
    if (card) { card.classList.add("current"); card.parentNode.insertBefore(card, card.parentNode.firstChild); }
  }
  var primaryKey = { windows: "windows-setup", mac: "macos-dmg", linux: "linux-deb" }[os] || null;

  applyLang(lang);

  // Stable names uploaded by CI next to the versioned installers, so
  // releases/latest/download/<name> always serves the newest binary directly.
  var LATEST_DL = "https://github.com/" + REPO + "/releases/latest/download/";
  var RELEASES = "https://github.com/" + REPO + "/releases";
  var ASSETS = {
    "windows-setup":    "Claude-Launcher-windows-setup.exe",
    "windows-msi":      "Claude-Launcher-windows.msi",
    "windows-portable": "Claude-Launcher-windows-portable.exe",
    "macos-dmg":        "Claude-Launcher-macos.dmg",
    "linux-deb":        "Claude-Launcher-linux.deb",
    "linux-rpm":        "Claude-Launcher-linux.rpm",
    "linux-appimage":   "Claude-Launcher-linux.AppImage"
  };
  if (primaryKey) {
    document.querySelectorAll(".js-dl-primary").forEach(function (a) { a.href = LATEST_DL + ASSETS[primaryKey]; });
  }

  // Version line, and a safety net: when the latest release lacks an asset
  // (or no release is published yet), send that link to the releases page instead of a 404.
  fetch("https://api.github.com/repos/" + REPO + "/releases/latest", { headers: { Accept: "application/vnd.github+json" } })
    .then(function (r) {
      if (r.status === 404) return { assets: null };
      if (!r.ok) throw new Error(r.status);
      return r.json();
    })
    .then(function (rel) {
      var names = (rel.assets || []).map(function (a) { return a.name; });
      Object.keys(ASSETS).forEach(function (key) {
        if (rel.assets && names.indexOf(ASSETS[key]) >= 0) return;
        document.querySelectorAll('[data-asset="' + key + '"]').forEach(function (a) { a.href = RELEASES; });
        if (key === primaryKey) {
          document.querySelectorAll(".js-dl-primary").forEach(function (a) { a.href = RELEASES; });
        }
      });
      if (rel.tag_name) { release = rel; renderDynamic(); }
    })
    .catch(function () {});

  // Terminal command demo: a looping replay of the real CLI screens (English strings of the CLI).
  (function () {
    var body = document.querySelector(".js-term");
    if (!body) return;
    var DIR = "~/projects/api";
    var PROFILES = [
      { name: "Personal", id: "personal", c: "c1", status: "Desktop open", s5: 62, s7: 31, mail: "me@example.com" },
      { name: "Work", id: "work", c: "c2", status: "CLI open", s5: 19, s7: 35, mail: "me@work.example.com" },
      { name: "Client", id: "client", c: "c3", status: "closed", s5: 84, s7: 47, mail: "dev@client.example.com" }
    ];
    function pad(s, n) { while (s.length < n) s += " "; return s; }
    function sp(cls, text) { return '<span class="' + cls + '">' + text + "</span>"; }
    function bar(label, pct) {
      var n = Math.round(pct / 12.5), cls = pct >= 80 ? "r" : pct >= 50 ? "y" : "g";
      var p = String(pct) + "%";
      return sp("d", label) + " " + sp(cls, new Array(n + 1).join("━")) + sp("d", new Array(9 - n).join("─")) + " " + ("    " + p).slice(-4);
    }
    function status(p) { return p.status === "closed" ? sp("d", pad(p.status, 14)) : sp("g", pad(p.status, 14)); }
    function menu(sel) {
      var out = [
        sp("a", "✻") + " " + sp("b", "Claude Launcher") + "  " + sp("d", "v0.4.0   Theme: Plain (t) · Bars: Thin (b)"),
        sp("d", "Folder: " + DIR),
        ""
      ];
      PROFILES.forEach(function (p, i) {
        var row = (i === sel ? sp("a", "❯") : " ") + " " + sp(p.c, "●") + " " + (i === sel ? sp("b", pad(p.name, 9)) : pad(p.name, 9)) +
          status(p) + bar("5h", p.s5) + " " + bar("7d", p.s7);
        out.push(i === sel ? '<span class="sel">' + row + "</span>" : row);
        if (i === sel) out.push("    " + sp("d", p.mail));
      });
      out.push("  " + sp("d", "+ New profile"), "", sp("d", "↑↓ select · Enter start · n new · r refresh · t theme · b bars · q quit"));
      return out;
    }
    function list() {
      return PROFILES.map(function (p) {
        return "  " + sp(p.c, "●") + " " + pad(p.name, 9) + sp("d", pad("(" + p.id + ")", 11)) + status(p) + sp("d", "5h " + p.s5 + "% · 7d " + p.s7 + "%");
      });
    }
    function starting(p) {
      return [sp(p.c, "●") + " Starting Claude Code with profile \"" + p.name + "\" in " + DIR, "", sp("a", "✻") + " " + sp("b", "Claude Code") + sp("d", "  signed in as " + p.mail), "", "&gt; "];
    }
    var PROMPT = sp("p", DIR) + sp("d", " $ ");
    var lines = [], typing = null;
    function draw(cursor) {
      var all = lines.slice();
      if (typing != null) all.push(PROMPT + typing);
      body.innerHTML = all.join("\n") + (cursor ? '<span class="cur"> </span>' : "");
    }

    if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
      lines = [PROMPT + "claude-launcher"].concat(menu(0));
      draw(false);
      return;
    }

    var visible = false, wake = null;
    function sleep(ms) {
      return new Promise(function (res) { setTimeout(res, ms); }).then(function () {
        if (visible) return;
        return new Promise(function (res) { wake = res; });
      });
    }
    async function type(cmd) {
      typing = "";
      draw(true);
      await sleep(500);
      for (var i = 0; i < cmd.length; i++) {
        typing += cmd[i];
        draw(true);
        await sleep(45 + Math.random() * 60);
      }
      await sleep(450);
      lines.push(PROMPT + typing);
      typing = null;
    }
    async function show(more, ms) { lines = lines.concat(more); draw(false); await sleep(ms); }
    function clear() { lines = []; draw(false); }

    async function loop() {
      for (;;) {
        clear();
        await type("claude-launcher");
        var top = lines.slice();
        for (var sel = 0; sel < 2; sel++) {
          lines = top.concat(menu(sel));
          draw(false);
          await sleep(sel === 0 ? 1700 : 1100);
        }
        clear();
        await show(starting(PROFILES[1]), 2600);
        clear();
        await type("claude-launcher list");
        await show(list(), 2400);
        await type("claude-launcher start clent");
        await show([sp("r", "Profile not found: clent"), sp("d", "Available profiles:")].concat(PROFILES.map(function (p) { return "  " + p.id; })), 1600);
        await type("claude-launcher start client");
        await show(starting(PROFILES[2]), 3000);
      }
    }
    var started = false;
    function onView(on) {
      visible = on;
      if (on && wake) { var w = wake; wake = null; w(); }
      if (on && !started) { started = true; loop(); }
    }
    if (!("IntersectionObserver" in window)) { onView(true); return; }
    new IntersectionObserver(function (entries) { onView(entries[0].isIntersecting); }, { threshold: 0.2 }).observe(body);
    lines = [PROMPT];
    draw(true);
  })();

  // Reveal blocks as they scroll into view. Without JS or with reduced motion, everything stays visible.
  var items = document.querySelectorAll(".section-head, .feature, .step, .free-list li, .free-grid > div, .privacy-card, .privacy-grid li, .showcase-grid > *, .platform, .faq details, .final h2, .final .cta-row");
  items.forEach(function (el) { el.classList.add("reveal"); });
  if (!("IntersectionObserver" in window) || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    items.forEach(function (el) { el.classList.add("in"); });
  } else {
    // Stagger siblings in the same grid.
    items.forEach(function (el) {
      var peers = el.parentElement ? el.parentElement.querySelectorAll(":scope > .reveal") : [];
      var i = Array.prototype.indexOf.call(peers, el);
      if (i > 0) el.style.setProperty("--d", Math.min(i, 8) * 0.07 + "s");
    });
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (!e.isIntersecting) return;
        var el = e.target;
        io.unobserve(el);
        // Once shown, drop the reveal classes so hover transitions apply again.
        el.addEventListener("transitionend", function done(ev) {
          if (ev.target !== el || ev.propertyName !== "transform") return;
          el.removeEventListener("transitionend", done);
          el.classList.remove("reveal", "in");
          el.style.removeProperty("--d");
        });
        el.classList.add("in");
      });
    }, { rootMargin: "0px 0px -8% 0px", threshold: 0.12 });
    items.forEach(function (el) { io.observe(el); });
  }

  var bar = document.getElementById("topbar");
  window.addEventListener("scroll", function () { bar.classList.toggle("scrolled", window.scrollY > 8); }, { passive: true });
})();
