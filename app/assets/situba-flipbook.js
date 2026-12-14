(function () {
    "use strict";

    var AR = 1400 / 990;
    var TURN_MS = 480;
    var SINGLE_TURN_MS = 380;
    var SINGLE_MAX_ANGLE = 108;

    function clamp(val, min, max) {
        return Math.max(min, Math.min(max, val));
    }

    function easeInOutCubic(t) {
        return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
    }

    var cache = window.__situbaFlipCache || (window.__situbaFlipCache = { map: {} });

    function preloadUrl(url, urgent) {
        if (!url) return;
        var entry = cache.map[url];
        if (!entry) {
            var img = new Image();
            img.decoding = "async";
            img.src = url;
            entry = { img: img, decoded: false };
            cache.map[url] = entry;
        }
        if (urgent && !entry.decoded && entry.img.decode) {
            entry.img.decode().then(
                function () { entry.decoded = true; },
                function () {}
            );
        }
    }

    function computeLayout(listLen, preferSpread, isFs) {
        var availW, availH;
        if (isFs) {
            availW = Math.max(240, window.innerWidth - 28);
            availH = Math.max(170, Math.floor((window.innerHeight - 28) * 0.86));
        } else {
            var vp = document.querySelector(".flip-book-viewport");
            var vpW = vp ? vp.clientWidth : window.innerWidth;
            availW = Math.max(240, vpW - 44);
            availH = Math.max(240, Math.min(window.innerHeight * 0.56, 500));
        }

        // Fullscreen always opens 2 pages side-by-side (Android Activity switches to landscape).
        // Normal portrait view always uses 1 sequential page (1, 2, 3, ...).
        var useSpread;
        if (listLen <= 1) {
            useSpread = false;
        } else if (isFs) {
            useSpread = true;
        } else {
            useSpread = !!preferSpread && window.innerWidth > window.innerHeight && availW >= 620;
        }

        var cols = useSpread ? 2 : 1;
        var maxPageW = availW / cols;
        var maxPageH = availH;
        var pageW, pageH;

        if (maxPageW / AR <= maxPageH) {
            pageW = Math.floor(maxPageW);
            pageH = Math.floor(pageW / AR);
        } else {
            pageH = Math.floor(maxPageH);
            pageW = Math.floor(pageH * AR);
        }

        pageW = Math.max(160, pageW);
        pageH = Math.max(114, pageH);

        return {
            cols: cols,
            useSpread: useSpread,
            pageW: pageW,
            pageH: pageH,
            bookW: pageW * cols,
            bookH: pageH
        };
    }

    function buildSpreads(count, useSpread) {
        var spreads = [];
        if (count <= 0) return spreads;
        if (!useSpread) {
            for (var i = 0; i < count; i++) {
                spreads.push({ L: null, R: i });
            }
            return spreads;
        }
        // Strict sequential 2-page pairing: (1,2), (3,4), (5,6), ..., (27,28), (29, null).
        for (var j = 0; j < count; j += 2) {
            spreads.push({
                L: j,
                R: j + 1 < count ? j + 1 : null
            });
        }
        return spreads;
    }

    function spreadForPage(spreads, pageIdx) {
        for (var i = 0; i < spreads.length; i++) {
            if (spreads[i].L === pageIdx || spreads[i].R === pageIdx) {
                return i;
            }
        }
        return 0;
    }

    function repPageOfSpread(spread) {
        if (!spread) return 0;
        return spread.L !== null ? spread.L : (spread.R !== null ? spread.R : 0);
    }

    function createFaceDom(className) {
        var el = document.createElement("div");
        el.className = className;

        var img = document.createElement("img");
        img.alt = "";
        img.loading = "eager";
        img.decoding = "async";
        img.draggable = false;

        var num = document.createElement("span");
        num.className = "sb-num";

        var shade = document.createElement("div");
        shade.className = "sb-shade";

        el.appendChild(img);
        el.appendChild(num);
        el.appendChild(shade);

        return {
            el: el,
            img: img,
            num: num,
            shade: shade,
            pageIdx: -999
        };
    }

    function setSlotPage(slot, list, pageIdx, emptyAsBlankPaper) {
        if (pageIdx === null || pageIdx === undefined || pageIdx < 0 || pageIdx >= list.length) {
            if (emptyAsBlankPaper) {
                slot.el.style.display = "block";
                slot.img.style.display = "none";
                slot.num.style.display = "none";
            } else {
                slot.el.style.display = "none";
            }
            slot.pageIdx = -1;
            return;
        }

        slot.el.style.display = "block";
        slot.img.style.display = "block";
        slot.num.style.display = "";

        if (slot.pageIdx !== pageIdx) {
            var item = list[pageIdx];
            if (slot.img.src !== item.url) {
                slot.img.src = item.url;
            }
            slot.img.alt = item.title || ("Halaman " + (pageIdx + 1));
            slot.num.textContent = String(pageIdx + 1);
            slot.pageIdx = pageIdx;
        }
    }

    var ctrl = {
        timer: null,
        fsTimer: null,
        resizeTimer: null,
        listenersBound: false,
        lastWinW: 0,
        lastWinH: 0,
        state: {
            pages: [],
            currentPage: 0,
            preferSpread: true,
            isFs: false
        },
        session: null,

        stopAnim: function (commit) {
            var s = this.session;
            if (!s) return;
            if (s.rafId !== null) {
                cancelAnimationFrame(s.rafId);
                s.rafId = null;
            }
            if (s.activeTurn) {
                if (commit && s.activeTurn.targetSpread !== undefined) {
                    s.currentSpread = s.activeTurn.targetSpread;
                }
                s.activeTurn = null;
                this.applyRest(s.currentSpread, true);
            }
        },

        destroy: function () {
            if (this.timer) {
                clearTimeout(this.timer);
                this.timer = null;
            }
            if (this.fsTimer) {
                clearTimeout(this.fsTimer);
                this.fsTimer = null;
            }
            this.stopAnim(false);
            if (this.session) {
                if (this.session.cleanupPointer) {
                    this.session.cleanupPointer();
                }
                this.session = null;
            }
            var mount = document.getElementById("situba-flipbook-mount");
            if (mount) mount.innerHTML = "";
        },

        notifyRust: function () {
            var s = this.session;
            if (!s) return;
            var rep = repPageOfSpread(s.spreads[s.currentSpread]);
            this.state.currentPage = rep;
            this.preloadNeighborhood(s.currentSpread);
            if (window.__situbaFlipSend) {
                window.__situbaFlipSend({
                    kind: "flip",
                    page: rep,
                    is_spread: s.layout.useSpread
                });
            }
        },

        preloadNeighborhood: function (spreadIdx) {
            var s = this.session;
            if (!s) return;
            var lo = Math.max(0, spreadIdx - 2);
            var hi = Math.min(s.spreads.length - 1, spreadIdx + 2);
            for (var i = lo; i <= hi; i++) {
                var sp = s.spreads[i];
                if (sp.L !== null && s.pages[sp.L]) preloadUrl(s.pages[sp.L].url, true);
                if (sp.R !== null && s.pages[sp.R]) preloadUrl(s.pages[sp.R].url, true);
            }
        },

        restOffsetPct: function (spread) {
            var s = this.session;
            if (!s || !s.layout.useSpread || !spread) return 0;
            if (spread.L === null) return -25;
            if (spread.R === null) return 25;
            return 0;
        },

        applyRest: function (spreadIdx, emitEvent) {
            var s = this.session;
            if (!s) return;
            s.currentSpread = clamp(spreadIdx, 0, s.spreads.length - 1);
            var sp = s.spreads[s.currentSpread];

            if (s.layout.useSpread) {
                setSlotPage(s.leftSlot, s.pages, sp.L, false);
                setSlotPage(s.rightSlot, s.pages, sp.R, false);
                s.spineEl.style.opacity = (sp.L !== null && sp.R !== null) ? "1" : "0";
            } else {
                s.leftSlot.el.style.display = "none";
                setSlotPage(s.rightSlot, s.pages, sp.R, false);
                s.spineEl.style.opacity = "0";
            }

            s.leafEl.style.display = "none";
            s.leafEl.style.opacity = "1";
            s.leafEl.style.transform = "translate3d(0, 0, 1px) rotateY(0deg)";
            s.frontSlot.shade.style.opacity = "0";
            s.backSlot.shade.style.opacity = "0";
            s.shadowLeft.style.opacity = "0";
            s.shadowRight.style.opacity = "0";

            var pct = this.restOffsetPct(sp);
            s.bookEl.style.transform = "translate3d(" + pct.toFixed(3) + "%, 0, 0)";

            if (emitEvent) {
                this.notifyRust();
            }
        },

        prepareTurn: function (dir) {
            var s = this.session;
            if (!s) return null;
            var nextIdx = s.currentSpread + dir;
            if (nextIdx < 0 || nextIdx >= s.spreads.length) return null;

            var fromSp = s.spreads[s.currentSpread];
            var toSp = s.spreads[nextIdx];

            if (s.layout.useSpread) {
                if (dir > 0) {
                    setSlotPage(s.leftSlot, s.pages, fromSp.L, false);
                    setSlotPage(s.rightSlot, s.pages, toSp.R, false);
                    setSlotPage(s.frontSlot, s.pages, fromSp.R, false);
                    setSlotPage(s.backSlot, s.pages, toSp.L, false);
                    s.spineEl.style.opacity = (fromSp.L !== null && toSp.R !== null) ? "1" : "0";
                } else {
                    setSlotPage(s.leftSlot, s.pages, toSp.L, false);
                    setSlotPage(s.rightSlot, s.pages, fromSp.R, false);
                    setSlotPage(s.frontSlot, s.pages, toSp.R, false);
                    setSlotPage(s.backSlot, s.pages, fromSp.L, false);
                    s.spineEl.style.opacity = (toSp.L !== null && fromSp.R !== null) ? "1" : "0";
                }
                s.fromPct = this.restOffsetPct(fromSp);
                s.toPct = this.restOffsetPct(toSp);
            } else {
                if (dir > 0) {
                    setSlotPage(s.rightSlot, s.pages, toSp.R, false);
                    setSlotPage(s.frontSlot, s.pages, fromSp.R, false);
                    setSlotPage(s.backSlot, s.pages, null, true);
                } else {
                    setSlotPage(s.rightSlot, s.pages, fromSp.R, false);
                    setSlotPage(s.frontSlot, s.pages, toSp.R, false);
                    setSlotPage(s.backSlot, s.pages, null, true);
                }
                s.fromPct = 0;
                s.toPct = 0;
            }

            s.leafEl.style.display = "block";

            var turn = {
                dir: dir,
                fromSpread: s.currentSpread,
                targetSpread: nextIdx,
                progress: 0
            };
            s.activeTurn = turn;
            this.renderTurnProgress(0);
            return turn;
        },

        // p is normalized along the turn trajectory: 0 = resting at fromSpread, 1 = landed at targetSpread.
        renderTurnProgress: function (p) {
            var s = this.session;
            if (!s || !s.activeTurn) return;
            var turn = s.activeTurn;
            p = clamp(p, 0, 1);
            turn.progress = p;

            if (s.layout.useSpread) {
                var angleProgress = turn.dir > 0 ? p : (1 - p);
                var deg = -180 * angleProgress;
                s.leafEl.style.opacity = "1";
                s.leafEl.style.transform = "translate3d(0, 0, 1px) rotateY(" + deg.toFixed(2) + "deg)";

                var pct = s.fromPct + (s.toPct - s.fromPct) * p;
                s.bookEl.style.transform = "translate3d(" + pct.toFixed(3) + "%, 0, 0)";

                var curve = Math.sin(Math.PI * angleProgress);
                var frontDark = Math.max(0, Math.sin(Math.PI * clamp(angleProgress * 2, 0, 1))) * 0.28;
                var backDark = Math.max(0, Math.sin(Math.PI * clamp((angleProgress - 0.5) * 2, 0, 1))) * 0.28;
                s.frontSlot.shade.style.opacity = frontDark.toFixed(3);
                s.backSlot.shade.style.opacity = backDark.toFixed(3);

                if (angleProgress <= 0.5) {
                    s.shadowRight.style.opacity = (curve * 0.36).toFixed(3);
                    s.shadowLeft.style.opacity = "0";
                } else {
                    s.shadowLeft.style.opacity = (curve * 0.36).toFixed(3);
                    s.shadowRight.style.opacity = "0";
                }
            } else {
                var e = turn.dir > 0 ? p : (1 - p);
                var sDeg = -SINGLE_MAX_ANGLE * e;
                var leafOpacity = 1;
                if (e > 0.68) {
                    leafOpacity = clamp(1 - (e - 0.68) / 0.32, 0, 1);
                }
                s.leafEl.style.opacity = leafOpacity.toFixed(3);
                s.leafEl.style.transform = "translate3d(0, 0, 1px) rotateY(" + sDeg.toFixed(2) + "deg)";

                var foldDark = Math.sin(Math.PI * Math.min(e, 0.85)) * 0.22;
                s.frontSlot.shade.style.opacity = foldDark.toFixed(3);
                s.shadowRight.style.opacity = ((1 - e) * Math.sin(Math.PI * e) * 0.32).toFixed(3);
                s.shadowLeft.style.opacity = "0";
            }
        },

        animateTurn: function (fromP, toP, durationMs, commitOnDone) {
            var s = this.session;
            if (!s || !s.activeTurn) return;
            if (s.rafId !== null) {
                cancelAnimationFrame(s.rafId);
                s.rafId = null;
            }
            var self = this;
            var startTs = null;
            var total = Math.max(120, durationMs || (s.layout.useSpread ? TURN_MS : SINGLE_TURN_MS));

            function step(ts) {
                if (!self.session || !self.session.activeTurn) return;
                if (startTs === null) startTs = ts;
                var raw = clamp((ts - startTs) / total, 0, 1);
                var eased = easeInOutCubic(raw);
                var p = fromP + (toP - fromP) * eased;
                self.renderTurnProgress(p);

                if (raw < 1) {
                    self.session.rafId = requestAnimationFrame(step);
                } else {
                    self.session.rafId = null;
                    var turn = self.session.activeTurn;
                    self.session.activeTurn = null;
                    if (commitOnDone) {
                        self.applyRest(turn.targetSpread, true);
                    } else {
                        self.applyRest(turn.fromSpread, false);
                    }
                }
            }

            s.rafId = requestAnimationFrame(step);
        },

        flipNext: function () {
            var s = this.session;
            if (!s) return;
            if (s.activeTurn) {
                this.stopAnim(true);
            }
            if (s.currentSpread >= s.spreads.length - 1) return;
            if (!this.prepareTurn(1)) return;
            this.animateTurn(0, 1, s.layout.useSpread ? TURN_MS : SINGLE_TURN_MS, true);
        },

        flipPrev: function () {
            var s = this.session;
            if (!s) return;
            if (s.activeTurn) {
                this.stopAnim(true);
            }
            if (s.currentSpread <= 0) return;
            if (!this.prepareTurn(-1)) return;
            this.animateTurn(0, 1, s.layout.useSpread ? TURN_MS : SINGLE_TURN_MS, true);
        },

        flipTo: function (pageIdx) {
            var s = this.session;
            if (!s) return;
            if (s.activeTurn) {
                this.stopAnim(true);
            }
            var target = spreadForPage(s.spreads, clamp(pageIdx, 0, s.pages.length - 1));
            if (target === s.currentSpread) return;

            var dir = target > s.currentSpread ? 1 : -1;
            if (Math.abs(target - s.currentSpread) > 1) {
                this.applyRest(target - dir, false);
            }
            if (!this.prepareTurn(dir)) {
                this.applyRest(target, true);
                return;
            }
            this.animateTurn(0, 1, s.layout.useSpread ? 380 : 320, true);
        },

        bindPointers: function (stageEl) {
            var self = this;
            var drag = null;

            function onDown(e) {
                if (!self.session || e.isPrimary === false) return;
                if (e.pointerType === "mouse" && e.button !== 0) return;

                if (self.session.activeTurn) {
                    self.stopAnim(true);
                }

                var rect = self.session.bookEl.getBoundingClientRect();
                var startRelX = (e.clientX - rect.left) / Math.max(rect.width, 1);

                drag = {
                    id: e.pointerId,
                    startX: e.clientX,
                    startY: e.clientY,
                    lastX: e.clientX,
                    lastTs: performance.now(),
                    vx: 0,
                    startRelX: startRelX,
                    mode: "pending", // pending | flip | scroll
                    dir: 0
                };
                if (stageEl.setPointerCapture) {
                    try { stageEl.setPointerCapture(e.pointerId); } catch (_) {}
                }
            }

            function onMove(e) {
                if (!drag || e.pointerId !== drag.id || !self.session) return;
                var dx = e.clientX - drag.startX;
                var dy = e.clientY - drag.startY;
                var now = performance.now();
                var dt = Math.max(8, now - drag.lastTs);
                drag.vx = (e.clientX - drag.lastX) / dt;
                drag.lastX = e.clientX;
                drag.lastTs = now;

                if (drag.mode === "pending") {
                    if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
                    if (!self.state.isFs && Math.abs(dy) > Math.abs(dx) * 1.15) {
                        drag.mode = "scroll";
                        return;
                    }
                    drag.mode = "flip";
                    drag.dir = dx < 0 ? 1 : -1;
                    if (!self.prepareTurn(drag.dir)) {
                        drag.mode = "noop";
                        return;
                    }
                }

                if (drag.mode === "flip") {
                    if (e.cancelable) e.preventDefault();
                    var span = Math.max(self.session.layout.pageW, 180);
                    var rawDx = drag.dir > 0 ? -dx : dx;
                    var p = clamp(rawDx / span, 0, 1);
                    self.renderTurnProgress(p);
                }
            }

            function onEnd(e) {
                if (!drag || e.pointerId !== drag.id || !self.session) return;
                var d = drag;
                drag = null;

                if (stageEl.releasePointerCapture) {
                    try { stageEl.releasePointerCapture(e.pointerId); } catch (_) {}
                }

                if (d.mode === "pending") {
                    if (d.startRelX >= 0.45) {
                        self.flipNext();
                    } else {
                        self.flipPrev();
                    }
                    return;
                }

                if (d.mode === "flip" && self.session.activeTurn) {
                    var p = self.session.activeTurn.progress;
                    var fastFlick = d.dir > 0 ? (d.vx < -0.32) : (d.vx > 0.32);
                    var shouldCommit = p >= 0.24 || (p >= 0.05 && fastFlick);
                    var baseDur = self.session.layout.useSpread ? TURN_MS : SINGLE_TURN_MS;
                    if (shouldCommit) {
                        self.animateTurn(p, 1, Math.max(150, Math.round(baseDur * (1 - p))), true);
                    } else {
                        self.animateTurn(p, 0, Math.max(140, Math.round(baseDur * p)), false);
                    }
                }
            }

            stageEl.addEventListener("pointerdown", onDown);
            stageEl.addEventListener("pointermove", onMove);
            stageEl.addEventListener("pointerup", onEnd);
            stageEl.addEventListener("pointercancel", onEnd);

            return function () {
                stageEl.removeEventListener("pointerdown", onDown);
                stageEl.removeEventListener("pointermove", onMove);
                stageEl.removeEventListener("pointerup", onEnd);
                stageEl.removeEventListener("pointercancel", onEnd);
            };
        },

        renderNow: function () {
            var mount = document.getElementById("situba-flipbook-mount");
            if (!mount) return;

            this.stopAnim(false);
            if (this.session && this.session.cleanupPointer) {
                this.session.cleanupPointer();
            }
            this.session = null;
            mount.innerHTML = "";

            var list = this.state.pages || [];
            if (!list.length) return;

            for (var i = 0; i < Math.min(list.length, 6); i++) {
                preloadUrl(list[i].url, true);
            }

            var layout = computeLayout(list.length, this.state.preferSpread, this.state.isFs);
            this.lastWinW = window.innerWidth;
            this.lastWinH = window.innerHeight;
            var spreads = buildSpreads(list.length, layout.useSpread);
            var safePage = clamp(this.state.currentPage || 0, 0, list.length - 1);
            var startSpread = spreadForPage(spreads, safePage);

            var stageEl = document.createElement("div");
            stageEl.className = "sb-stage" + (layout.useSpread ? " is-spread" : " is-single");
            stageEl.style.width = layout.bookW + "px";
            stageEl.style.height = layout.bookH + "px";

            var bookEl = document.createElement("div");
            bookEl.className = "sb-book";
            bookEl.style.width = layout.bookW + "px";
            bookEl.style.height = layout.bookH + "px";

            var leftSlot = createFaceDom("sb-page sb-left");
            var rightSlot = createFaceDom(layout.useSpread ? "sb-page sb-right" : "sb-page sb-right is-solo");

            var shadowLeft = document.createElement("div");
            shadowLeft.className = "sb-shadow sb-shadow-left";
            var shadowRight = document.createElement("div");
            shadowRight.className = "sb-shadow sb-shadow-right";
            var spineEl = document.createElement("div");
            spineEl.className = "sb-spine";

            var leafEl = document.createElement("div");
            leafEl.className = layout.useSpread ? "sb-leaf" : "sb-leaf is-solo";
            var frontSlot = createFaceDom("sb-face sb-front");
            var backSlot = createFaceDom("sb-face sb-back");
            leafEl.appendChild(frontSlot.el);
            leafEl.appendChild(backSlot.el);

            bookEl.appendChild(leftSlot.el);
            bookEl.appendChild(rightSlot.el);
            bookEl.appendChild(shadowLeft);
            bookEl.appendChild(shadowRight);
            bookEl.appendChild(spineEl);
            bookEl.appendChild(leafEl);

            stageEl.appendChild(bookEl);
            mount.appendChild(stageEl);

            this.session = {
                pages: list,
                layout: layout,
                spreads: spreads,
                currentSpread: startSpread,
                stageEl: stageEl,
                bookEl: bookEl,
                leftSlot: leftSlot,
                rightSlot: rightSlot,
                shadowLeft: shadowLeft,
                shadowRight: shadowRight,
                spineEl: spineEl,
                leafEl: leafEl,
                frontSlot: frontSlot,
                backSlot: backSlot,
                fromPct: 0,
                toPct: 0,
                activeTurn: null,
                rafId: null,
                cleanupPointer: this.bindPointers(stageEl)
            };

            this.applyRest(startSpread, true);
        },

        scheduleRelayout: function () {
            if (!this.state.pages || !this.state.pages.length) return;
            clearTimeout(this.resizeTimer);
            var self = this;
            this.resizeTimer = setTimeout(function () {
                self.renderNow();
            }, 110);
        },

        mount: function (newPages, opts) {
            this.state = {
                pages: newPages || [],
                currentPage: (opts && opts.startPage) || 0,
                preferSpread: opts ? !!opts.preferSpread : true,
                isFs: opts ? !!opts.isFs : false
            };

            for (var i = 0; i < this.state.pages.length; i++) {
                preloadUrl(this.state.pages[i].url, i < 6);
            }

            if (!this.listenersBound) {
                this.listenersBound = true;
                var self = this;
                var onResize = function () { self.scheduleRelayout(); };
                window.addEventListener("resize", onResize);
                window.addEventListener("orientationchange", onResize);
                if (window.screen && window.screen.orientation && window.screen.orientation.addEventListener) {
                    window.screen.orientation.addEventListener("change", onResize);
                }
            }

            if (this.timer) clearTimeout(this.timer);
            if (this.fsTimer) clearTimeout(this.fsTimer);
            var self2 = this;
            requestAnimationFrame(function () {
                self2.timer = setTimeout(function () {
                    self2.renderNow();
                }, 50);
            });
            if (this.state.isFs) {
                // Re-fit cleanly after Android finishes rotating Activity to landscape.
                this.fsTimer = setTimeout(function () {
                    if (self2.state.isFs && (window.innerWidth !== self2.lastWinW || window.innerHeight !== self2.lastWinH)) {
                        self2.renderNow();
                    }
                }, 380);
            }
        }
    };

    window.__situbaFlip = ctrl;
})();
