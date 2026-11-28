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
            let phase = 0, rafId = 0, lastTs = 0;

            const pts = Array.from({{ length: 48 }}, (_, i) => ({{
                u: ((i * 37) % 100) / 100,
                v: ((i * 61 + 17) % 100) / 100,
                vx: (((i * 29) % 100) / 100 - 0.5) * 26,
                vy: (((i * 53) % 100) / 100 - 0.5) * 26,
                r: 1.3 + ((i * 19) % 10) * 0.24,
                z: 0.38 + ((i * 41) % 10) * 0.062,
                tw: (i * 1.13) % 6.28
            }}));

            const meteors = Array.from({{ length: 4 }}, (_, i) => ({{
                x: (i * 0.27) % 1.0,
                y: (i * 0.19) % 0.6,
                len: 95 + i * 32,
                spd: 340 + i * 65,
                wait: i * 1.1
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

            const drawFrame = (dt) => {{
                const ds = host.dataset;
                const style = ds.style || 'ambient';
                const intensity = Math.max(0.1, Math.min(1.0, parseFloat(ds.intensity || '0.65')));
                const speed = (ds.reduced === 'true') ? 0 : Math.max(0.2, Math.min(2.0, parseFloat(ds.speed || '1.0')));
                const mouseOn = ds.mouse === 'true' && hasPtr;
                const isLight = ds.mode === 'light';
                const rgb = ds.rgb || '56, 189, 248';
                const lightRgb = ds.lightRgb || '125, 211, 252';
                const baseInk = isLight ? '15, 23, 42' : '248, 250, 252';

                if (mouseOn) {{
                    mx += (tx - mx) * Math.min(1, dt * 10);
                    my += (ty - my) * Math.min(1, dt * 10);
                    if (style === 'ambient') {{
                        host.style.setProperty('--cw-bd-mx', mx.toFixed(1) + 'px');
                        host.style.setProperty('--cw-bd-my', my.toFixed(1) + 'px');
                    }}
                }}

                ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
                ctx.clearRect(0, 0, w, h);
                if (style === 'solid' || style === 'ambient') return;

                phase += dt * speed;

                if (style === 'particles') {{
                    for (let i = 0; i < pts.length; i++) {{
                        const p = pts[i];
                        p.v -= (dt * speed * 14 * p.z) / Math.max(240, h);
                        p.u += Math.sin(phase * 0.9 + p.tw) * dt * 0.012 * speed * p.z;
                        if (p.v < -0.04) p.v = 1.04;
                        if (p.u < -0.04) p.u = 1.04;
                        if (p.u > 1.04) p.u = -0.04;
                        let px = p.u * w, py = p.v * h;
                        if (mouseOn) {{
                            const dx = px - mx, dy = py - my;
                            const d2 = dx * dx + dy * dy;
                            if (d2 < 19600 && d2 > 1) {{
                                const d = Math.sqrt(d2);
                                const push = (1 - d / 140) * 22 * p.z;
                                px += (dx / d) * push;
                                py += (dy / d) * push;
                            }}
                        }}
                        const pulse = 0.65 + 0.35 * Math.sin(phase * 1.8 + p.tw);
                        const a = (isLight ? 0.55 : 0.72) * intensity * p.z * pulse;
                        const grad = ctx.createRadialGradient(px, py, 0, px, py, p.r * 4.2);
                        grad.addColorStop(0, `rgba(${{rgb}}, ${{a.toFixed(3)}})`);
                        grad.addColorStop(1, `rgba(${{rgb}}, 0)`);
                        ctx.fillStyle = grad;
                        ctx.beginPath();
                        ctx.arc(px, py, p.r * 4.2, 0, 6.283);
                        ctx.fill();
                        ctx.fillStyle = `rgba(${{i % 3 === 0 ? baseInk : rgb}}, ${{Math.min(0.92, a * 1.35).toFixed(3)}})`;
                        ctx.beginPath();
                        ctx.arc(px, py, p.r, 0, 6.283);
                        ctx.fill();
                    }}
                }} else if (style === 'constellation') {{
                    const count = 40;
                    const coords = [];
                    for (let i = 0; i < count; i++) {{
                        const p = pts[i];
                        p.u += (p.vx * dt * speed) / Math.max(320, w);
                        p.v += (p.vy * dt * speed) / Math.max(240, h);
                        if (p.u < 0 || p.u > 1) {{ p.vx = -p.vx; p.u = Math.max(0, Math.min(1, p.u)); }}
                        if (p.v < 0 || p.v > 1) {{ p.vy = -p.vy; p.v = Math.max(0, Math.min(1, p.v)); }}
                        coords.push([p.u * w, p.v * h, p.r]);
                    }}
                    const linkDist = Math.min(138, Math.max(88, w * 0.12));
                    const linkD2 = linkDist * linkDist;
                    ctx.lineWidth = 1;
                    for (let i = 0; i < count; i++) {{
                        const [x1, y1, r1] = coords[i];
                        for (let j = i + 1; j < count; j++) {{
                            const dx = x1 - coords[j][0], dy = y1 - coords[j][1];
                            const d2 = dx * dx + dy * dy;
                            if (d2 < linkD2) {{
                                const al = (1 - Math.sqrt(d2) / linkDist) * (isLight ? 0.28 : 0.34) * intensity;
                                ctx.strokeStyle = `rgba(${{rgb}}, ${{al.toFixed(3)}})`;
                                ctx.beginPath();
                                ctx.moveTo(x1, y1);
                                ctx.lineTo(coords[j][0], coords[j][1]);
                                ctx.stroke();
                            }}
                        }}
                        if (mouseOn) {{
                            const dx = x1 - mx, dy = y1 - my;
                            const d2 = dx * dx + dy * dy;
                            if (d2 < 24000) {{
                                const al = (1 - Math.sqrt(d2) / 155) * 0.52 * intensity;
                                ctx.strokeStyle = `rgba(${{rgb}}, ${{al.toFixed(3)}})`;
                                ctx.beginPath();
                                ctx.moveTo(x1, y1);
                                ctx.lineTo(mx, my);
                                ctx.stroke();
                            }}
                        }}
                        ctx.fillStyle = `rgba(${{rgb}}, ${{((isLight ? 0.55 : 0.72) * intensity).toFixed(3)}})`;
                        ctx.beginPath();
                        ctx.arc(x1, y1, r1 * 0.9, 0, 6.283);
                        ctx.fill();
                    }}
                }} else if (style === 'dot-matrix') {{
                    const gap = 26;
                    const cx = w * 0.5, cy = h * 0.5;
                    for (let y = (gap * 0.5); y < h; y += gap) {{
                        for (let x = (gap * 0.5); x < w; x += gap) {{
                            const dc = Math.hypot(x - cx, y - cy);
                            const wave = 0.5 + 0.5 * Math.sin(dc * 0.018 - phase * 1.9);
                            let boost = 0;
                            if (mouseOn) {{
                                const dm = Math.hypot(x - mx, y - my);
                                if (dm < 145) boost = Math.pow(1 - dm / 145, 1.6);
                            }}
                            const rad = 1.1 + wave * 0.6 + boost * 2.1;
                            if (boost > 0.06 || wave > 0.78) {{
                                const al = Math.min(0.88, (0.14 + wave * 0.22 + boost * 0.62) * intensity);
                                ctx.fillStyle = `rgba(${{rgb}}, ${{al.toFixed(3)}})`;
                            }} else {{
                                const al = (isLight ? 0.15 : 0.16) * intensity * (0.6 + wave * 0.4);
                                ctx.fillStyle = `rgba(${{baseInk}}, ${{al.toFixed(3)}})`;
                            }}
                            ctx.beginPath();
                            ctx.arc(x, y, rad, 0, 6.283);
                            ctx.fill();
                        }}
                    }}
                }} else if (style === 'wave-flow') {{
                    const tilt = mouseOn ? ((my / h) - 0.5) * 28 : 0;
                    const pShift = mouseOn ? ((mx / w) - 0.5) * 1.2 : 0;
                    for (let k = 0; k < 4; k++) {{
                        const baseY = h * (0.42 + k * 0.12) + tilt * (1 - k * 0.2);
                        const amp = (22 + k * 9) * (0.6 + intensity * 0.5);
                        const freq = 0.0045 + k * 0.0011;
                        const ph = phase * (0.75 + k * 0.18) + k * 1.3 + pShift;
                        ctx.beginPath();
                        for (let x = 0; x <= w + 16; x += 16) {{
                            const y = baseY + Math.sin(x * freq + ph) * amp + Math.cos(x * freq * 0.55 - ph * 0.7) * (amp * 0.45);
                            if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
                        }}
                        ctx.strokeStyle = `rgba(${{k % 2 === 0 ? rgb : lightRgb}}, ${{((isLight ? 0.36 : 0.46) * intensity).toFixed(3)}})`;
                        ctx.lineWidth = 1.4;
                        ctx.stroke();
                        ctx.lineTo(w, h);
                        ctx.lineTo(0, h);
                        ctx.closePath();
                        const wg = ctx.createLinearGradient(0, baseY - amp, 0, h);
                        wg.addColorStop(0, `rgba(${{rgb}}, ${{((isLight ? 0.11 : 0.14) * intensity).toFixed(3)}})`);
                        wg.addColorStop(1, `rgba(${{rgb}}, 0)`);
                        ctx.fillStyle = wg;
                        ctx.fill();
                    }}
                }} else if (style === 'meteor') {{
                    for (let i = 0; i < 28; i++) {{
                        const p = pts[i];
                        const tw = 0.35 + 0.65 * Math.sin(phase * 1.6 + p.tw);
                        ctx.fillStyle = `rgba(${{baseInk}}, ${{((isLight ? 0.18 : 0.26) * tw * intensity).toFixed(3)}})`;
                        ctx.beginPath();
                        ctx.arc(p.u * w, p.v * h, p.r * 0.7, 0, 6.283);
                        ctx.fill();
                    }}
                    const cosA = 0.838, sinA = 0.545;
                    for (let i = 0; i < meteors.length; i++) {{
                        const m = meteors[i];
                        if (m.wait > 0) {{ m.wait -= dt * speed; continue; }}
                        m.x += (cosA * m.spd * dt * speed) / Math.max(400, w);
                        m.y += (sinA * m.spd * dt * speed) / Math.max(300, h);
                        const hx = m.x * w, hy = m.y * h;
                        const tx0 = hx - cosA * m.len, ty0 = hy - sinA * m.len;
                        const mg = ctx.createLinearGradient(tx0, ty0, hx, hy);
                        mg.addColorStop(0, `rgba(${{rgb}}, 0)`);
                        mg.addColorStop(0.75, `rgba(${{rgb}}, ${{(0.42 * intensity).toFixed(3)}})`);
                        mg.addColorStop(1, `rgba(${{lightRgb}}, ${{(0.9 * intensity).toFixed(3)}})`);
                        ctx.strokeStyle = mg;
                        ctx.lineWidth = 1.8;
                        ctx.beginPath();
                        ctx.moveTo(tx0, ty0);
                        ctx.lineTo(hx, hy);
                        ctx.stroke();
                        if (hx - m.len > w || hy - m.len > h) {{
                            m.x = -0.1 + ((i * 0.31 + phase * 0.17) % 0.75);
                            m.y = -0.12;
                            m.wait = 0.4 + ((i * 0.73) % 1.8);
                        }}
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
                rafId = requestAnimationFrame(loop);
            }};
            rafId = requestAnimationFrame(loop);
        }})();
        "#
    )
}
