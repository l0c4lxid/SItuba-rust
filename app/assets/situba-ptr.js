(function () {
  window.__situbaPtrTrigger = function () {
    try {
      dioxus.send("refresh");
    } catch (_) {}
  };

  function ensureDrop() {
    var root = document.getElementById("situba-ptr-drop");
    if (root) return root;
    root = document.createElement("div");
    root.id = "situba-ptr-drop";
    root.setAttribute("aria-live", "polite");
    root.innerHTML =
      '<svg id="situba-ptr-svg" width="140" height="130" viewBox="0 0 140 130" aria-hidden="true">' +
      "<defs>" +
      '<linearGradient id="situbaPtrGrad" x1="0" y1="0" x2="0" y2="1">' +
      '<stop offset="0%" stop-color="#34D399"/>' +
      '<stop offset="100%" stop-color="#059669"/>' +
      "</linearGradient>" +
      "</defs>" +
      '<path class="ptr-drop-path" fill="url(#situbaPtrGrad)" d="M70 0 L70 0 Z"/>' +
      "</svg>" +
      '<div class="ptr-orb">' +
      '<span class="ptr-ring ptr-ring-1" aria-hidden="true"></span>' +
      '<span class="ptr-ring ptr-ring-2" aria-hidden="true"></span>' +
      '<span class="ptr-icon" aria-hidden="true">' +
      '<svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor">' +
      '<path d="M5.463 4.433A9.961 9.961 0 0 1 12 2c5.523 0 10 4.477 10 10 0 2.136-.67 4.116-1.81 5.74L17 12h3A8 8 0 0 0 6.46 6.228l-.997-1.795zm13.074 15.134A9.961 9.961 0 0 1 12 22C6.477 22 2 17.523 2 12c0-2.136.67-4.116 1.81-5.74L7 12H4a8 8 0 0 0 13.54 5.772l.997 1.795z"/>' +
      "</svg>" +
      "</span>" +
      "</div>" +
      '<div class="ptr-caption">Tarik untuk segarkan</div>';
    document.body.appendChild(root);
    return root;
  }

  if (window.__situbaPtrInstalled) return;
  window.__situbaPtrInstalled = true;

  var THRESHOLD = 64;
  var MAX_PULL = 102;
  var startX = 0;
  var startY = 0;
  var pull = 0;
  var tracking = false;
  var pulling = false;
  var refreshing = false;
  var safetyTimer = null;

  function getScrollTop() {
    return Math.max(
      window.scrollY || 0,
      document.documentElement ? document.documentElement.scrollTop || 0 : 0,
      document.body ? document.body.scrollTop || 0 : 0
    );
  }

  function hasScrolledAncestor(node) {
    var cur = node;
    while (cur && cur !== document.body && cur !== document.documentElement) {
      if (cur.scrollTop && cur.scrollTop > 0) {
        return true;
      }
      cur = cur.parentElement;
    }
    return false;
  }

  function hasBlockingOverlay() {
    if (document.body && document.body.classList.contains("flipbook-fs-open")) {
      return true;
    }
    return !!document.querySelector(
      ".update-modal-backdrop, .swal-backdrop, .mobile-sheet, .sidenav.is-open"
    );
  }

  function buildDropPath(cy, r) {
    var cx = 70;
    var baseHalf = Math.min(44, 18 + cy * 0.28);
    var neckHalf = Math.max(5.5, r * 0.42 - cy * 0.06);
    var midY = cy * 0.5;
    return (
      "M " + (cx - baseHalf) + " 0 " +
      "C " + (cx - baseHalf * 0.48) + " " + (midY * 0.45) + ", " +
      (cx - neckHalf) + " " + (cy - r * 1.1) + ", " +
      (cx - r) + " " + cy + " " +
      "A " + r + " " + r + " 0 1 0 " + (cx + r) + " " + cy + " " +
      "C " + (cx + neckHalf) + " " + (cy - r * 1.1) + ", " +
      (cx + baseHalf * 0.48) + " " + (midY * 0.45) + ", " +
      (cx + baseHalf) + " 0 Z"
    );
  }

  function renderPull(dist) {
    var root = ensureDrop();
    var pathEl = root.querySelector(".ptr-drop-path");
    var orb = root.querySelector(".ptr-orb");
    var icon = root.querySelector(".ptr-icon");
    var caption = root.querySelector(".ptr-caption");

    var ratio = Math.min(dist / THRESHOLD, 1);
    var cy = Math.round(24 + dist * 0.62);
    var r = 19 + ratio * 4;
    var ready = dist >= THRESHOLD;

    root.classList.add("is-visible");
    root.classList.remove("is-refreshing");
    root.classList.toggle("is-ready", ready);
    root.style.opacity = String(Math.min(1, 0.3 + ratio * 0.7));

    if (pathEl) {
      pathEl.style.opacity = "1";
      pathEl.setAttribute("d", buildDropPath(cy, r));
    }
    if (orb) {
      orb.style.top = cy + "px";
      orb.style.transform =
        "translate(-50%, -50%) scale(" + (0.76 + ratio * 0.28).toFixed(3) + ")";
    }
    if (icon) {
      icon.classList.remove("ptr-spinning");
      icon.style.transform = "rotate(" + Math.round(ratio * 240) + "deg)";
    }
    if (caption) {
      caption.style.top = cy + r + 10 + "px";
      caption.textContent = ready ? "Lepas untuk segarkan" : "Tarik untuk segarkan";
    }
  }

  function resetDrop() {
    var root = document.getElementById("situba-ptr-drop");
    if (!root) return;
    root.classList.remove("is-visible", "is-ready", "is-refreshing");
    root.style.opacity = "";
    var pathEl = root.querySelector(".ptr-drop-path");
    var orb = root.querySelector(".ptr-orb");
    var icon = root.querySelector(".ptr-icon");
    var caption = root.querySelector(".ptr-caption");
    if (pathEl) {
      pathEl.style.opacity = "";
      pathEl.setAttribute("d", "M70 0 L70 0 Z");
    }
    if (orb) {
      orb.style.top = "";
      orb.style.transform = "";
    }
    if (icon) {
      icon.classList.remove("ptr-spinning");
      icon.style.transform = "";
    }
    if (caption) {
      caption.style.top = "";
      caption.textContent = "Tarik untuk segarkan";
    }
  }

  window.__situbaPtrDone = function () {
    if (safetyTimer) {
      clearTimeout(safetyTimer);
      safetyTimer = null;
    }
    refreshing = false;
    tracking = false;
    pulling = false;
    pull = 0;
    resetDrop();
  };

  window.addEventListener(
    "touchstart",
    function (e) {
      if (refreshing || window.__situbaPtrDisabled) return;
      if (!e.touches || e.touches.length !== 1) return;
      if (getScrollTop() > 2 || hasBlockingOverlay() || hasScrolledAncestor(e.target)) {
        tracking = false;
        return;
      }
      startX = e.touches[0].clientX;
      startY = e.touches[0].clientY;
      pull = 0;
      pulling = false;
      tracking = true;
    },
    { passive: true }
  );

  window.addEventListener(
    "touchmove",
    function (e) {
      if (!tracking || refreshing || window.__situbaPtrDisabled) return;
      if (!e.touches || e.touches.length !== 1) return;

      var dy = e.touches[0].clientY - startY;
      var dx = Math.abs(e.touches[0].clientX - startX);

      if (dy <= 4 || getScrollTop() > 2) {
        if (pulling) {
          pulling = false;
          resetDrop();
        }
        tracking = false;
        return;
      }

      if (!pulling) {
        if (dy > 14 && dy > dx * 1.5 && getScrollTop() <= 2) {
          pulling = true;
        } else {
          return;
        }
      }

      pull = Math.min((dy - 14) * 0.48, MAX_PULL);
      renderPull(pull);
    },
    { passive: true }
  );

  function finishTouch() {
    if (!tracking) return;
    var shouldRefresh = pulling && pull >= THRESHOLD && !refreshing;
    tracking = false;
    pulling = false;
    pull = 0;

    if (!shouldRefresh) {
      resetDrop();
      return;
    }

    refreshing = true;
    var root = ensureDrop();
    var pathEl = root.querySelector(".ptr-drop-path");
    var orb = root.querySelector(".ptr-orb");
    var icon = root.querySelector(".ptr-icon");
    var caption = root.querySelector(".ptr-caption");

    root.classList.add("is-visible", "is-ready", "is-refreshing");
    root.style.opacity = "1";
    if (pathEl) {
      pathEl.style.opacity = "0";
    }
    if (orb) {
      orb.style.top = "52px";
      orb.style.transform = "translate(-50%, -50%) scale(1)";
    }
    if (icon) {
      icon.style.transform = "";
      icon.classList.add("ptr-spinning");
    }
    if (caption) {
      caption.style.top = "84px";
      caption.textContent = "Memuat ulang…";
    }

    if (safetyTimer) clearTimeout(safetyTimer);
    safetyTimer = setTimeout(function () {
      window.__situbaPtrDone && window.__situbaPtrDone();
    }, 2500);

    window.__situbaPtrTrigger && window.__situbaPtrTrigger();
  }

  window.addEventListener("touchend", finishTouch, { passive: true });
  window.addEventListener("touchcancel", finishTouch, { passive: true });
})();
