pub fn build_backdrop_init_script(host_id: &str) -> String {
    format!(
        r#"
        (() => {{
            const host = document.querySelector('[data-cw-backdrop-id="{host_id}"]');
            if (!host || host.__cwBdInit) return;
            host.__cwBdInit = true;
            const canvas = host.querySelector('canvas');
            if (!canvas) return;
            const ctx = canvas.getContext('2d');
            if (!ctx) return;

            let w = 1, h = 1, dpr = 1;
            let tx = -9999, ty = -9999, mx = -9999, my = -9999, hasPtr = false;
            let phase = 0, lastTs = 0;

            const pts = Array.from({{ length: 68 }}, (_, i) => ({{
                u: (i * 0.754877666 + 0.13) % 1,
                v: (i * 0.569840291 + 0.29) % 1,
                r: 1.25 + ((i * 19) % 10) * 0.25,
                z: 0.36 + ((i * 41) % 11) * 0.06,
                tw: (i * 1.37) % 6.283,
                rot: (i * 0.91) % 6.283
            }}));

            const syncSize = () => {{
                const r = host.getBoundingClientRect();
                w = Math.max(1, r.width);
                h = Math.max(1, r.height);
                dpr = Math.min(window.devicePixelRatio || 1, 2);
                canvas.width = Math.floor(w * dpr);
                canvas.height = Math.floor(h * dpr);
            }};
            syncSize();

            const onMove = (e) => {{
                const r = host.getBoundingClientRect();
                const x = e.clientX - r.left;
                const y = e.clientY - r.top;
                if (x >= -40 && x <= r.width + 40 && y >= -40 && y <= r.height + 40) {{
                    if (!hasPtr) {{ mx = x; my = y; hasPtr = true; host.setAttribute('data-has-pointer', 'true'); }}
                    tx = x; ty = y;
                }} else if (hasPtr) {{
                    hasPtr = false;
                    host.setAttribute('data-has-pointer', 'false');
                }}
            }};
            const onLeave = () => {{
                hasPtr = false;
                host.setAttribute('data-has-pointer', 'false');
            }};
            window.addEventListener('mousemove', onMove, {{ passive: true }});
            window.addEventListener('mouseleave', onLeave, {{ passive: true }});
            const ro = new ResizeObserver(() => {{ syncSize(); drawFrame(0.016); }});
            ro.observe(host);

            const wrap = (val, pad) => {{
                if (val < -pad) return 1 + pad;
                if (val > 1 + pad) return -pad;
                return val;
            }};

            const repel = (px, py, radius, strength) => {{
                if (!hasPtr) return [px, py, 0];
                const dx = px - mx, dy = py - my;
                const d2 = dx * dx + dy * dy;
                if (d2 < radius * radius && d2 > 1) {{
                    const d = Math.sqrt(d2);
                    const k = 1 - d / radius;
                    return [px + (dx / d) * k * strength, py + (dy / d) * k * strength, k];
                }}
                return [px, py, 0];
            }};

            const drawFrame = (dt) => {{
                const ds = host.dataset;
                const style = ds.style || 'ambient';
                const intensity = Math.max(0.1, Math.min(1.0, parseFloat(ds.intensity || '0.65')));
                const speed = (ds.reduced === 'true') ? 0 : Math.max(0.2, Math.min(2.0, parseFloat(ds.speed || '1.0')));
                const mouseOn = ds.mouse === 'true' && hasPtr;
                const isLight = ds.mode === 'light';
                const rgb = ds.rgb || '56, 189, 248';
                const lightRgb = ds.lightRgb || '125, 211, 252';
                const baseInk = isLight ? '30, 41, 59' : '248, 250, 252';

                if (mouseOn) {{
                    mx += (tx - mx) * Math.min(1, dt * 10);
                    my += (ty - my) * Math.min(1, dt * 10);
                    host.style.setProperty('--cw-bd-mx', mx.toFixed(1) + 'px');
                    host.style.setProperty('--cw-bd-my', my.toFixed(1) + 'px');
                }}

                ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
                ctx.clearRect(0, 0, w, h);
                if (style === 'ambient') return;

                phase += dt * speed;

                if (style === 'particles') {{
                    for (let i = 0; i < 52; i++) {{
                        const p = pts[i];
                        p.v = wrap(p.v - (dt * speed * 14 * p.z) / Math.max(240, h), 0.04);
                        p.u = wrap(p.u + Math.sin(phase * 0.9 + p.tw) * dt * 0.012 * speed * p.z, 0.04);
                        let px = p.u * w, py = p.v * h;
                        if (mouseOn) [px, py] = repel(px, py, 145, 24 * p.z);
                        const pulse = 0.65 + 0.35 * Math.sin(phase * 1.8 + p.tw);
                        const a = (isLight ? 0.56 : 0.74) * intensity * p.z * pulse;
                        const grad = ctx.createRadialGradient(px, py, 0, px, py, p.r * 4.3);
                        grad.addColorStop(0, `rgba(${{rgb}}, ${{a.toFixed(3)}})`);
                        grad.addColorStop(1, `rgba(${{rgb}}, 0)`);
                        ctx.fillStyle = grad;
                        ctx.beginPath();
                        ctx.arc(px, py, p.r * 4.3, 0, 6.283);
                        ctx.fill();
                        ctx.fillStyle = `rgba(${{i % 3 === 0 ? baseInk : rgb}}, ${{Math.min(0.92, a * 1.35).toFixed(3)}})`;
                        ctx.beginPath();
                        ctx.arc(px, py, p.r, 0, 6.283);
                        ctx.fill();
                    }}
                }} else if (style === 'stars') {{
                    const parX = mouseOn ? (mx - w * 0.5) * 0.032 : 0;
                    const parY = mouseOn ? (my - h * 0.5) * 0.032 : 0;
                    for (let i = 0; i < pts.length; i++) {{
                        const p = pts[i];
                        p.u = wrap(p.u + (dt * speed * 2.8 * p.z) / Math.max(360, w), 0.03);
                        p.v = wrap(p.v - (dt * speed * 1.6 * p.z) / Math.max(260, h), 0.03);
                        const px = p.u * w + parX * p.z;
                        const py = p.v * h + parY * p.z;
                        let boost = 0;
                        if (mouseOn) {{
                            const dm = Math.hypot(px - mx, py - my);
                            if (dm < 160) boost = (1 - dm / 160) * 0.55;
                        }}
                        const tw = 0.24 + 0.76 * Math.pow(0.5 + 0.5 * Math.sin(phase * (1.25 + (i % 5) * 0.32) + p.tw), 1.8);
                        const al = Math.min(0.96, ((isLight ? 0.52 : 0.78) * tw + boost) * intensity * (0.45 + p.z * 0.6));
                        const col = (i % 3 === 0) ? rgb : ((i % 3 === 1) ? lightRgb : baseInk);
                        const rad = p.r * (0.72 + tw * 0.45 + boost * 0.5);
                        const halo = ctx.createRadialGradient(px, py, 0, px, py, rad * 4.2);
                        halo.addColorStop(0, `rgba(${{col}}, ${{(al * 0.65).toFixed(3)}})`);
                        halo.addColorStop(1, `rgba(${{col}}, 0)`);
                        ctx.fillStyle = halo;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 4.2, 0, 6.283);
                        ctx.fill();

                        if (i % 4 === 0 || boost > 0.18) {{
                            const arm = rad * (3.6 + tw * 2.8 + boost * 3.0);
                            ctx.strokeStyle = `rgba(${{col}}, ${{(al * 0.78).toFixed(3)}})`;
                            ctx.lineWidth = isLight ? 1.15 : 1.0;
                            ctx.beginPath();
                            ctx.moveTo(px - arm, py); ctx.lineTo(px + arm, py);
                            ctx.moveTo(px, py - arm); ctx.lineTo(px, py + arm);
                            ctx.stroke();
                        }}
                        ctx.fillStyle = `rgba(${{col}}, ${{al.toFixed(3)}})`;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 0.9, 0, 6.283);
                        ctx.fill();
                    }}
                }} else if (style === 'snow') {{
                    const snowCore = isLight ? rgb : '248, 250, 252';
                    const snowSub = isLight ? '100, 116, 139' : lightRgb;
                    for (let i = 0; i < 64; i++) {{
                        const p = pts[i];
                        p.v = wrap(p.v + (dt * speed * (18 + 26 * p.z)) / Math.max(260, h), 0.05);
                        p.u = wrap(p.u + Math.sin(phase * 1.05 + p.tw) * dt * 0.022 * speed * p.z, 0.05);
                        let px = p.u * w, py = p.v * h;
                        if (mouseOn) [px, py] = repel(px, py, 150, 28 * p.z);
                        const al = (isLight ? 0.56 : 0.76) * intensity * (0.42 + p.z * 0.6);
                        const rad = (1.4 + (i % 5) * 0.65) * (0.65 + p.z * 0.55);
                        const glow = ctx.createRadialGradient(px, py, 0, px, py, rad * 3.2);
                        glow.addColorStop(0, `rgba(${{i % 2 === 0 ? snowCore : snowSub}}, ${{(al * 0.55).toFixed(3)}})`);
                        glow.addColorStop(1, `rgba(${{snowSub}}, 0)`);
                        ctx.fillStyle = glow;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 3.2, 0, 6.283);
                        ctx.fill();

                        if (i % 3 === 0 && rad > 2.1) {{
                            const ang = p.rot + phase * 0.35 * (i % 2 === 0 ? 1 : -1);
                            const arm = rad * 2.1;
                            ctx.strokeStyle = `rgba(${{snowCore}}, ${{(al * 0.85).toFixed(3)}})`;
                            ctx.lineWidth = 1.05;
                            ctx.beginPath();
                            for (let k = 0; k < 3; k++) {{
                                const a = ang + k * 1.0472;
                                const cx = Math.cos(a) * arm, cy = Math.sin(a) * arm;
                                ctx.moveTo(px - cx, py - cy);
                                ctx.lineTo(px + cx, py + cy);
                            }}
                            ctx.stroke();
                        }} else {{
                            ctx.fillStyle = `rgba(${{i % 3 === 1 ? snowSub : snowCore}}, ${{al.toFixed(3)}})`;
                            ctx.beginPath();
                            ctx.arc(px, py, rad, 0, 6.283);
                            ctx.fill();
                        }}
                    }}
                }} else if (style === 'fireflies') {{
                    const warmRgb = isLight ? '217, 119, 6' : '251, 191, 36';
                    for (let i = 0; i < 36; i++) {{
                        const p = pts[i];
                        const vx = Math.cos(phase * 0.65 + p.tw * 1.9) + 0.5 * Math.sin(phase * 1.1 - p.tw);
                        const vy = Math.sin(phase * 0.55 + p.tw * 1.4) + 0.5 * Math.cos(phase * 0.9 + p.tw * 2.1);
                        p.u = wrap(p.u + (vx * dt * speed * 14 * p.z) / Math.max(320, w), 0.06);
                        p.v = wrap(p.v + (vy * dt * speed * 14 * p.z) / Math.max(240, h), 0.06);
                        let px = p.u * w, py = p.v * h;
                        if (mouseOn) {{
                            const dx = mx - px, dy = my - py;
                            const d = Math.hypot(dx, dy);
                            if (d < 190 && d > 4) {{
                                const pull = (1 - d / 190) * 18 * p.z;
                                px += (dx / d) * pull - (dy / d) * pull * 0.6;
                                py += (dy / d) * pull + (dx / d) * pull * 0.6;
                            }}
                        }}
                        const pulse = 0.14 + 0.86 * Math.pow(0.5 + 0.5 * Math.sin(phase * 1.45 + p.tw * 2.6), 2.3);
                        const col = (i % 2 === 0) ? rgb : ((i % 4 === 1) ? warmRgb : lightRgb);
                        const al = (isLight ? 0.58 : 0.82) * pulse * intensity * (0.5 + p.z * 0.55);
                        const rad = p.r * (1.05 + pulse * 0.55);
                        const bloom = ctx.createRadialGradient(px, py, 0, px, py, rad * 6.8);
                        bloom.addColorStop(0, `rgba(${{col}}, ${{al.toFixed(3)}})`);
                        bloom.addColorStop(0.45, `rgba(${{col}}, ${{(al * 0.32).toFixed(3)}})`);
                        bloom.addColorStop(1, `rgba(${{col}}, 0)`);
                        ctx.fillStyle = bloom;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 6.8, 0, 6.283);
                        ctx.fill();
                        ctx.fillStyle = `rgba(${{isLight ? col : '255, 251, 235'}}, ${{Math.min(0.96, al * 1.25).toFixed(3)}})`;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 0.85, 0, 6.283);
                        ctx.fill();
                    }}
                }} else if (style === 'bokeh') {{
                    const parX = mouseOn ? (mx - w * 0.5) * 0.045 : 0;
                    const parY = mouseOn ? (my - h * 0.5) * 0.045 : 0;
                    for (let i = 0; i < 24; i++) {{
                        const p = pts[i];
                        p.v = wrap(p.v - (dt * speed * 9 * p.z) / Math.max(280, h), 0.14);
                        p.u = wrap(p.u + Math.sin(phase * 0.45 + p.tw) * dt * 0.008 * speed * p.z, 0.14);
                        const px = p.u * w + parX * p.z;
                        const py = p.v * h + parY * p.z;
                        const rad = (18 + (i % 7) * 6.5) * (0.65 + p.z * 0.55);
                        const breathe = 0.72 + 0.28 * Math.sin(phase * 0.95 + p.tw);
                        const col = (i % 3 === 0) ? rgb : ((i % 3 === 1) ? lightRgb : '129, 140, 248');
                        const al = (isLight ? 0.17 : 0.22) * intensity * breathe;
                        const disc = ctx.createRadialGradient(px, py, rad * 0.1, px, py, rad);
                        disc.addColorStop(0, `rgba(${{col}}, ${{(al * 0.45).toFixed(3)}})`);
                        disc.addColorStop(0.76, `rgba(${{col}}, ${{al.toFixed(3)}})`);
                        disc.addColorStop(1, `rgba(${{col}}, 0)`);
                        ctx.fillStyle = disc;
                        ctx.beginPath();
                        ctx.arc(px, py, rad, 0, 6.283);
                        ctx.fill();
                        ctx.strokeStyle = `rgba(${{col}}, ${{(al * 1.45).toFixed(3)}})`;
                        ctx.lineWidth = 1.15;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 0.88, 0, 6.283);
                        ctx.stroke();
                    }}
                }} else if (style === 'bubbles') {{
                    for (let i = 0; i < 30; i++) {{
                        const p = pts[i];
                        p.v = wrap(p.v - (dt * speed * (16 + 18 * p.z)) / Math.max(260, h), 0.08);
                        p.u = wrap(p.u + Math.sin(phase * 1.2 + p.tw) * dt * 0.015 * speed * p.z, 0.08);
                        let px = p.u * w, py = p.v * h;
                        if (mouseOn) [px, py] = repel(px, py, 150, 30 * p.z);
                        const rad = (6.5 + (i % 6) * 3.4) * (0.65 + p.z * 0.5);
                        const col = (i % 2 === 0) ? rgb : lightRgb;
                        const al = (isLight ? 0.34 : 0.42) * intensity * (0.5 + p.z * 0.5);
                        const shell = ctx.createRadialGradient(px, py, rad * 0.25, px, py, rad);
                        shell.addColorStop(0, `rgba(${{col}}, 0.02)`);
                        shell.addColorStop(0.78, `rgba(${{col}}, ${{(al * 0.38).toFixed(3)}})`);
                        shell.addColorStop(1, `rgba(${{col}}, ${{(al * 0.85).toFixed(3)}})`);
                        ctx.fillStyle = shell;
                        ctx.beginPath();
                        ctx.arc(px, py, rad, 0, 6.283);
                        ctx.fill();
                        ctx.strokeStyle = `rgba(${{col}}, ${{Math.min(0.85, al * 1.35).toFixed(3)}})`;
                        ctx.lineWidth = 1.1;
                        ctx.stroke();
                        ctx.strokeStyle = `rgba(255, 255, 255, ${{Math.min(0.82, al * (isLight ? 1.5 : 1.3)).toFixed(3)}})`;
                        ctx.lineWidth = 1.35;
                        ctx.beginPath();
                        ctx.arc(px, py, rad * 0.66, -2.55, -1.65);
                        ctx.stroke();
                    }}
                }} else if (style === 'petals') {{
                    for (let i = 0; i < 36; i++) {{
                        const p = pts[i];
                        p.v = wrap(p.v + (dt * speed * (15 + 18 * p.z)) / Math.max(260, h), 0.06);
                        p.u = wrap(p.u + (dt * speed * (9 + 11 * Math.sin(phase * 0.75 + p.tw))) / Math.max(340, w), 0.06);
                        let px = p.u * w, py = p.v * h;
                        if (mouseOn) [px, py] = repel(px, py, 155, 28 * p.z);
                        const len = (5.5 + (i % 5) * 1.6) * (0.68 + p.z * 0.48);
                        const wid = len * 0.62;
                        const rot = p.rot + phase * (0.85 + (i % 3) * 0.25) + Math.sin(phase * 1.4 + p.tw) * 0.35;
                        const flip = 0.38 + 0.62 * Math.abs(Math.cos(phase * 1.3 + p.tw));
                        const col = (i % 2 === 0) ? rgb : lightRgb;
                        const al = (isLight ? 0.48 : 0.62) * intensity * (0.48 + p.z * 0.52);
                        ctx.save();
                        ctx.translate(px, py);
                        ctx.rotate(rot);
                        ctx.scale(1, flip);
                        const pg = ctx.createLinearGradient(0, -len, 0, len);
                        pg.addColorStop(0, `rgba(${{lightRgb}}, ${{Math.min(0.92, al * 1.15).toFixed(3)}})`);
                        pg.addColorStop(1, `rgba(${{col}}, ${{(al * 0.65).toFixed(3)}})`);
                        ctx.fillStyle = pg;
                        ctx.beginPath();
                        ctx.moveTo(0, -len);
                        ctx.quadraticCurveTo(wid, -len * 0.15, 0, len);
                        ctx.quadraticCurveTo(-wid, -len * 0.15, 0, -len);
                        ctx.fill();
                        ctx.restore();
                    }}
                }}
            }};

            const loop = (ts) => {{
                if (!document.body.contains(host)) {{
                    window.removeEventListener('mousemove', onMove);
                    window.removeEventListener('mouseleave', onLeave);
                    ro.disconnect();
                    return;
                }}
                const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 0.016;
                lastTs = ts;
                if (document.visibilityState !== 'hidden') {{
                    drawFrame(dt);
                }}
                requestAnimationFrame(loop);
            }};
            requestAnimationFrame(loop);
        }})();
        "#
    )
}
