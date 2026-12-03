mod cursor;
mod cursor_extra;
mod cursor_particles;
mod scenes_classic;
mod scenes_extra;

use cursor::CURSOR_FX_JS;
use cursor_extra::CURSOR_EXTRA_JS;
use cursor_particles::CURSOR_PARTICLES_JS;
use scenes_classic::SCENES_CLASSIC_JS;
use scenes_extra::SCENES_EXTRA_JS;

const HELPERS_JS: &str = r#"
    const glowCache = new Map();
    const getGlowSprite = (col) => {
        let sp = glowCache.get(col);
        if (sp) return sp;
        if (glowCache.size > 16) glowCache.clear();
        sp = document.createElement('canvas');
        sp.width = 96; sp.height = 96;
        const gctx = sp.getContext('2d');
        if (gctx) {
            const g = gctx.createRadialGradient(48, 48, 0, 48, 48, 48);
            g.addColorStop(0, `rgba(${col}, 1)`);
            g.addColorStop(0.45, `rgba(${col}, 0.37)`);
            g.addColorStop(1, `rgba(${col}, 0)`);
            gctx.fillStyle = g;
            gctx.fillRect(0, 0, 96, 96);
        }
        glowCache.set(col, sp);
        return sp;
    };

    const drawGlow = (px, py, rad, col, alpha) => {
        if (alpha <= 0.004 || rad <= 0.5) return;
        ctx.globalAlpha = Math.min(1, alpha);
        ctx.drawImage(getGlowSprite(col), px - rad, py - rad, rad * 2, rad * 2);
        ctx.globalAlpha = 1;
    };

    const wrap = (val, pad) => {
        if (val < -pad) return 1 + pad;
        if (val > 1 + pad) return -pad;
        return val;
    };

    const repel = (px, py, radius, strength) => {
        if (!hasPtr) return [px, py];
        const dx = px - mx, dy = py - my;
        const d2 = dx * dx + dy * dy;
        if (d2 < radius * radius && d2 > 1) {
            const d = Math.sqrt(d2);
            const k = 1 - d / radius;
            return [px + (dx / d) * k * strength, py + (dy / d) * k * strength];
        }
        return [px, py];
    };

    const snowCache = new Map();
    const getSnowSprite = (col) => {
        let sp = snowCache.get(col);
        if (sp) return sp;
        if (snowCache.size > 8) snowCache.clear();
        sp = document.createElement('canvas');
        sp.width = 64; sp.height = 64;
        const sctx = sp.getContext('2d');
        if (sctx) {
            const c = 32, rad = 26;
            sctx.strokeStyle = `rgba(${col}, 1)`;
            sctx.lineWidth = 2.6;
            sctx.lineCap = 'round';
            sctx.beginPath();
            for (let k = 0; k < 6; k++) {
                const a = k * 1.04719755;
                const ux = Math.cos(a), uy = Math.sin(a);
                const nx = -uy, ny = ux;
                sctx.moveTo(c, c);
                sctx.lineTo(c + ux * rad, c + uy * rad);
                const b1 = rad * 0.62, t1 = rad * 0.87, s1 = rad * 0.24;
                sctx.moveTo(c + ux * t1 - nx * s1, c + uy * t1 - ny * s1);
                sctx.lineTo(c + ux * b1, c + uy * b1);
                sctx.lineTo(c + ux * t1 + nx * s1, c + uy * t1 + ny * s1);
                const b2 = rad * 0.34, t2 = rad * 0.57, s2 = rad * 0.27;
                sctx.moveTo(c + ux * t2 - nx * s2, c + uy * t2 - ny * s2);
                sctx.lineTo(c + ux * b2, c + uy * b2);
                sctx.lineTo(c + ux * t2 + nx * s2, c + uy * t2 + ny * s2);
            }
            sctx.stroke();
            sctx.fillStyle = `rgba(${col}, 1)`;
            sctx.beginPath();
            sctx.arc(c, c, 3.4, 0, 6.283);
            sctx.fill();
        }
        snowCache.set(col, sp);
        return sp;
    };

    const drawSnowflake = (px, py, rad, ang, col, haloCol, alpha) => {
        if (alpha <= 0.004 || rad <= 0.5) return;
        drawGlow(px, py, rad * 1.55, haloCol, alpha * 0.42);
        const sp = getSnowSprite(col);
        const sz = rad * 2.46;
        ctx.save();
        ctx.globalAlpha = Math.min(1, alpha);
        ctx.translate(px, py);
        ctx.rotate(ang);
        ctx.drawImage(sp, -sz * 0.5, -sz * 0.5, sz, sz);
        ctx.restore();
    };

    const drawAmbientOrbs = (intensity, isLight, rgb, lightRgb) => {
        const diag = Math.max(w, h);
        drawGlow(
            w * (0.18 + 0.08 * Math.sin(phase * 0.314)),
            h * (0.16 + 0.07 * Math.cos(phase * 0.314)),
            diag * 0.50,
            rgb,
            (isLight ? 0.22 : 0.29) * intensity
        );
        drawGlow(
            w * (0.48 - 0.06 * Math.cos(phase * 0.285 + 2.4)),
            h * (0.86 - 0.07 * Math.sin(phase * 0.285 + 2.4)),
            diag * 0.50,
            lightRgb,
            (isLight ? 0.18 : 0.24) * intensity
        );
    };

    const sparkleCache = new Map();
    const getSparkleSprite = (col) => {
        let sp = sparkleCache.get(col);
        if (sp) return sp;
        if (sparkleCache.size > 12) sparkleCache.clear();
        sp = document.createElement('canvas');
        sp.width = 48; sp.height = 48;
        const sctx = sp.getContext('2d');
        if (sctx) {
            const c = 24, arm = 22, w0 = arm * 0.22;
            sctx.fillStyle = `rgba(${col}, 1)`;
            sctx.beginPath();
            sctx.moveTo(c, c - arm);
            sctx.quadraticCurveTo(c + w0, c - w0, c + arm, c);
            sctx.quadraticCurveTo(c + w0, c + w0, c, c + arm);
            sctx.quadraticCurveTo(c - w0, c + w0, c - arm, c);
            sctx.quadraticCurveTo(c - w0, c - w0, c, c - arm);
            sctx.fill();
        }
        sparkleCache.set(col, sp);
        return sp;
    };

    const drawStarSparkle = (px, py, arm, col, alpha) => {
        if (alpha <= 0.004 || arm <= 0.5) return;
        ctx.globalAlpha = Math.min(1, alpha);
        ctx.drawImage(getSparkleSprite(col), px - arm, py - arm, arm * 2, arm * 2);
        ctx.globalAlpha = 1;
    };
"#;

pub fn build_backdrop_init_script(host_id: &str) -> String {
    format!(
        r#"
        (() => {{
            const host = document.querySelector('[data-cw-backdrop-id="{host_id}"]');
            if (!host || host.__cwBdInit) return;
            host.__cwBdInit = true;
            const canvas = host.querySelector('canvas');
            if (!canvas) return;
            const ctx = canvas.getContext('2d', {{ alpha: true, desynchronized: true }}) || canvas.getContext('2d');
            if (!ctx) return;

            let w = 1, h = 1, hostLeft = 0, hostTop = 0, rectDirty = false, dpr = 1, isMobile = false, pScale = 1;
            let tx = -9999, ty = -9999, mx = -9999, my = -9999, pmx = -9999, pmy = -9999, hasPtr = false, lastMoveTs = 0;
            let phase = 0, lastTs = 0, lastDrawTs = 0, rafId = 0, resumeTimer = 0, canvasClean = true;
            let touchBusy = false, scrollBusyUntil = 0;
            let winFocused = typeof document.hasFocus === 'function' ? document.hasFocus() : true;
            const trail = [];
            const ripples = [];
            const sparks = [];
            const swarm = [];
            const blooms = [];
            const cParticles = [];
            let lastRippleX = -9999, lastRippleY = -9999, idlePulseTimer = 0, sparkCarry = 0, sparkSeq = 0;
            let lastBloomX = -9999, lastBloomY = -9999, bloomIdleTimer = 0, cPartCarry = 0;

            const pts = Array.from({{ length: 68 }}, (_, i) => ({{
                u: (i * 0.754877666 + 0.13) % 1,
                v: (i * 0.569840291 + 0.29) % 1,
                r: 2.2 + ((i * 19) % 10) * 0.32,
                z: 0.38 + ((i * 41) % 11) * 0.062,
                tw: (i * 1.37) % 6.283,
                rot: (i * 0.91) % 6.283
            }}));

            const syncSize = () => {{
                const r = host.getBoundingClientRect();
                hostLeft = r.left;
                hostTop = r.top;
                rectDirty = false;
                w = Math.max(1, r.width);
                h = Math.max(1, r.height);
                isMobile = typeof window.matchMedia === 'function'
                    && window.matchMedia('(max-width: 768px), (pointer: coarse)').matches;
                pScale = isMobile ? 0.42 : 1.0;
                dpr = Math.min(window.devicePixelRatio || 1, isMobile ? 0.85 : 1.15);
                const nw = Math.floor(w * dpr), nh = Math.floor(h * dpr);
                if (canvas.width !== nw || canvas.height !== nh) {{
                    canvas.width = nw;
                    canvas.height = nh;
                    canvasClean = false;
                }}
            }};
            syncSize();

            {HELPERS_JS}
            {SCENES_CLASSIC_JS}
            {SCENES_EXTRA_JS}
            {CURSOR_PARTICLES_JS}
            {CURSOR_EXTRA_JS}
            {CURSOR_FX_JS}

            const drawFrame = (dt) => {{
                const ds = host.dataset;
                const ambientOn = ds.ambient === 'true';
                const style = ds.style || 'particles';
                const mouseFx = ds.mouseEffect || 'spotlight';
                const intensity = Math.max(0.1, Math.min(1.0, parseFloat(ds.intensity || '0.78')));
                const vis = 0.42 + 0.58 * intensity;
                const reduced = ds.reduced === 'true';
                const rawSpeed = Math.max(0.2, Math.min(2.0, parseFloat(ds.speed || '1.0')));
                const speed = reduced ? 0 : rawSpeed;
                const mouseOn = ds.mouse === 'true' && hasPtr;
                const isLight = ds.mode === 'light';
                const rgb = ds.rgb || '56, 189, 248';
                const lightRgb = ds.lightRgb || '125, 211, 252';
                const baseInk = isLight ? '30, 41, 59' : '255, 255, 255';

                let moveDist = 0;
                if (mouseOn) {{
                    pmx = mx; pmy = my;
                    const k = 1 - Math.exp(-dt * 18);
                    mx += (tx - mx) * k;
                    my += (ty - my) * k;
                    moveDist = Math.hypot(mx - pmx, my - pmy);
                }}

                const hasScene = style !== 'none' && style !== 'ambient';
                const hasResidual = trail.length > 0 || ripples.length > 0 || sparks.length > 0 || blooms.length > 0 || swarm.length > 0 || cParticles.length > 0;
                const needsCanvasMouse = mouseOn && !(mouseFx === 'field' && reduced);

                if (!ambientOn && !hasScene && !needsCanvasMouse && !hasResidual) {{
                    if (!canvasClean) {{
                        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
                        ctx.clearRect(0, 0, w, h);
                        canvasClean = true;
                    }}
                    return false;
                }}

                ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
                ctx.clearRect(0, 0, w, h);
                canvasClean = false;

                phase += dt * (reduced ? 0 : rawSpeed);

                if (ambientOn) {{
                    drawAmbientOrbs(intensity, isLight, rgb, lightRgb);
                }}

                if (hasScene) {{
                    if (!drawClassicScene(style, dt, speed, vis, mouseOn, isLight, rgb, lightRgb, baseInk)) {{
                        drawExtraScene(style, dt, speed, vis, mouseOn, isLight, rgb, lightRgb, baseInk);
                    }}
                }}

                drawCursorFx(mouseFx, mouseOn, reduced, dt, rawSpeed, vis, moveDist, isLight, rgb, lightRgb);
                return !reduced || mouseOn || hasResidual;
            }};

            const cleanup = () => {{
                if (rafId) {{ cancelAnimationFrame(rafId); rafId = 0; }}
                if (resumeTimer) {{ clearTimeout(resumeTimer); resumeTimer = 0; }}
                window.removeEventListener('mousemove', onMove);
                window.removeEventListener('mouseleave', onLeave);
                window.removeEventListener('touchstart', onTouchStart);
                window.removeEventListener('touchend', onTouchEnd);
                window.removeEventListener('touchcancel', onTouchEnd);
                window.removeEventListener('scroll', onScroll, true);
                window.removeEventListener('blur', onBlur);
                window.removeEventListener('focus', onFocus);
                document.removeEventListener('visibilitychange', onVis);
                ro.disconnect();
                mo.disconnect();
            }};

            const scheduleResume = (ms) => {{
                if (!resumeTimer) {{
                    resumeTimer = setTimeout(() => {{
                        resumeTimer = 0;
                        lastTs = 0;
                        ensureLoop();
                    }}, ms);
                }}
            }};

            const loop = (ts) => {{
                rafId = 0;
                if (!document.body.contains(host)) {{ cleanup(); return; }}
                if (document.visibilityState === 'hidden') return;
                if (host.dataset.pauseBlur === 'true' && !winFocused) return;
                if (isMobile && (touchBusy || ts < scrollBusyUntil)) {{
                    scheduleResume(140);
                    return;
                }}
                const ptrActive = hasPtr && (ts - lastMoveTs < 450);
                const minInterval = (host.dataset.style === 'none' && !ptrActive)
                    ? 36.0
                    : (ptrActive ? 15.8 : 33.0);
                if (lastDrawTs && ts - lastDrawTs < minInterval) {{
                    rafId = requestAnimationFrame(loop);
                    return;
                }}
                const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
                lastTs = ts;
                lastDrawTs = ts;
                if (drawFrame(dt)) {{
                    rafId = requestAnimationFrame(loop);
                }} else {{
                    lastTs = 0;
                }}
            }};

            const ensureLoop = () => {{
                if (!rafId && document.visibilityState !== 'hidden') {{
                    rafId = requestAnimationFrame(loop);
                }}
            }};

            const onTouchStart = () => {{ touchBusy = true; }};
            const onTouchEnd = (e) => {{
                if (!e.touches || e.touches.length === 0) {{
                    touchBusy = false;
                    scrollBusyUntil = performance.now() + 120;
                    scheduleResume(130);
                }}
            }};
            const onScroll = () => {{
                rectDirty = true;
                if (isMobile) {{
                    scrollBusyUntil = performance.now() + 160;
                }}
            }};

            const onMove = (e) => {{
                if (rectDirty) {{
                    const r = host.getBoundingClientRect();
                    hostLeft = r.left;
                    hostTop = r.top;
                    rectDirty = false;
                }}
                const x = e.clientX - hostLeft;
                const y = e.clientY - hostTop;
                if (x >= -40 && x <= w + 40 && y >= -40 && y <= h + 40) {{
                    if (!hasPtr) {{
                        mx = x; my = y; pmx = x; pmy = y;
                        hasPtr = true;
                    }}
                    tx = x; ty = y;
                    lastMoveTs = performance.now();
                    if (host.dataset.mouse === 'true') ensureLoop();
                }} else if (hasPtr) {{
                    hasPtr = false;
                }}
            }};
            const onLeave = () => {{
                hasPtr = false;
            }};
            const onVis = () => {{ if (document.visibilityState === 'visible') {{ lastTs = 0; ensureLoop(); }} }};
            const onBlur = () => {{ winFocused = false; }};
            const onFocus = () => {{ winFocused = true; lastTs = 0; ensureLoop(); }};

            window.addEventListener('mousemove', onMove, {{ passive: true }});
            window.addEventListener('mouseleave', onLeave, {{ passive: true }});
            window.addEventListener('touchstart', onTouchStart, {{ passive: true }});
            window.addEventListener('touchend', onTouchEnd, {{ passive: true }});
            window.addEventListener('touchcancel', onTouchEnd, {{ passive: true }});
            window.addEventListener('scroll', onScroll, {{ passive: true, capture: true }});
            window.addEventListener('blur', onBlur, {{ passive: true }});
            window.addEventListener('focus', onFocus, {{ passive: true }});
            document.addEventListener('visibilitychange', onVis);
            const ro = new ResizeObserver(() => {{ syncSize(); drawFrame(0.016); ensureLoop(); }});
            ro.observe(host);
            const mo = new MutationObserver(() => {{ drawFrame(0.016); ensureLoop(); }});
            mo.observe(host, {{
                attributes: true,
                attributeFilter: ['data-ambient', 'data-style', 'data-mouse', 'data-mouse-effect', 'data-pause-blur', 'data-intensity', 'data-speed', 'data-mode', 'data-rgb', 'data-light-rgb', 'data-reduced']
            }});
            ensureLoop();
        }})();
        "#
    )
}

#[cfg(test)]
mod tests {
    use super::build_backdrop_init_script;

    #[test]
    fn backdrop_script_has_balanced_delimiters_and_presets() {
        let js = build_backdrop_init_script("cw-bd-test");
        assert_eq!(js.chars().filter(|&c| c == '{').count(), js.chars().filter(|&c| c == '}').count());
        assert_eq!(js.chars().filter(|&c| c == '(').count(), js.chars().filter(|&c| c == ')').count());
        assert_eq!(js.chars().filter(|&c| c == '[').count(), js.chars().filter(|&c| c == ']').count());
        assert!(!js.contains("style === 'waves'"));
        assert!(js.contains("getGlowSprite"));
        assert!(js.contains("getSnowSprite"));
        assert!(js.contains("getSparkleSprite"));
        for token in [
            "aurora", "constellation", "meteors", "rain", "embers", "prism",
            "spotlight", "trail", "ripples", "sparkles", "snow", "petals", "bubbles",
            "orbit", "swarm", "vortex", "bloom", "halo", "field",
        ] {
            assert!(js.contains(token), "missing {token}");
        }
    }
}
