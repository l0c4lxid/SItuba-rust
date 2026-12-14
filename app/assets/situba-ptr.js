(function () {
  window.__situbaPtrTrigger = function () {
    try {
      dioxus.send("refresh");
    } catch (_) {}
  };

  function ensurePill() {
    var pill = document.getElementById("situba-ptr-pill");
    if (pill) return pill;
    pill = document.createElement("div");
    pill.id = "situba-ptr-pill";
    pill.setAttribute("aria-live", "polite");
    pill.innerHTML =
      '<span class="ptr-icon" aria-hidden="true">' +
      '<svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor">' +
      '<path d="M5.463 4.433A9.961 9.961 0 0 1 12 2c5.523 0 10 4.477 10 10 0 2.136-.67 4.116-1.81 5.74L17 12h3A8 8 0 0 0 6.46 6.228l-.997-1.795zm13.074 15.134A9.961 9.961 0 0 1 12 22C6.477 22 2 17.523 2 12c0-2.136.67-4.116 1.81-5.74L7 12H4a8 8 0 0 0 13.54 5.772l.997 1.795z"/>' +
      "</svg>" +
      "</span>" +
      '<span class="ptr-label">Tarik untuk memuat ulang</span>';
    document.body.appendChild(pill);
    return pill;
  }

  if (window.__situbaPtrInstalled) return;
  window.__situbaPtrInstalled = true;

  var THRESHOLD = 60;
  var MAX_PULL = 92;
  var startX = 0;
  var startY = 0;
  var pull = 0;
  var tracking = false;
  var pulling = false;
  var refreshing = false;
  var safetyTimer = null;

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

  function atPageTop() {
    return (window.scrollY || 0) <= 1 && (document.documentElement.scrollTop || 0) <= 1;
  }

  function renderPull(dist) {
    var pill = ensurePill();
    var icon = pill.querySelector(".ptr-icon");
    var label = pill.querySelector(".ptr-label");
    var ratio = Math.min(dist / THRESHOLD, 1);

    pill.classList.add("is-visible");
    pill.style.transform =
      "translate(-50%, " + Math.round(dist - 48) + "px)";
    pill.style.opacity = String(Math.max(0.25, ratio));
    if (icon) {
      icon.style.transform = "rotate(" + Math.round(ratio * 220) + "deg)";
    }
    if (label) {
      label.textContent =
        dist >= THRESHOLD
          ? "Lepas untuk memuat ulang"
          : "Tarik untuk memuat ulang";
    }
  }

  function resetPill() {
    var pill = document.getElementById("situba-ptr-pill");
    if (!pill) return;
    pill.classList.remove("is-visible", "is-refreshing");
    pill.style.transform = "";
    pill.style.opacity = "";
    var icon = pill.querySelector(".ptr-icon");
    var label = pill.querySelector(".ptr-label");
    if (icon) {
      icon.classList.remove("ptr-spinning");
      icon.style.transform = "";
    }
    if (label) {
      label.textContent = "Tarik untuk memuat ulang";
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
    resetPill();
  };

  window.addEventListener(
    "touchstart",
    function (e) {
      if (refreshing || window.__situbaPtrDisabled) return;
      if (!e.touches || e.touches.length !== 1) return;
      if (!atPageTop() || hasBlockingOverlay() || hasScrolledAncestor(e.target)) {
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

      if (!pulling) {
        if (dy <= 0 || dx > dy) {
          tracking = false;
          return;
        }
        if (dy > 8 && dy > dx * 1.3 && atPageTop()) {
          pulling = true;
        } else {
          return;
        }
      }

      pull = Math.min(dy * 0.45, MAX_PULL);
      if (e.cancelable) {
        e.preventDefault();
      }
      renderPull(pull);
    },
    { passive: false }
  );

  function finishTouch() {
    if (!tracking) return;
    var shouldRefresh = pulling && pull >= THRESHOLD && !refreshing;
    tracking = false;
    pulling = false;
    pull = 0;

    if (!shouldRefresh) {
      resetPill();
      return;
    }

    refreshing = true;
    var pill = ensurePill();
    var icon = pill.querySelector(".ptr-icon");
    var label = pill.querySelector(".ptr-label");
    pill.classList.add("is-visible", "is-refreshing");
    pill.style.transform = "translate(-50%, 16px)";
    pill.style.opacity = "1";
    if (icon) {
      icon.style.transform = "";
      icon.classList.add("ptr-spinning");
    }
    if (label) {
      label.textContent = "Memuat ulang…";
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
