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
