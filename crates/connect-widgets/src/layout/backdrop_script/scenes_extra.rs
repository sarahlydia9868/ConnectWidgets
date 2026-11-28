pub const SCENES_EXTRA_JS: &str = r#"
    const drawExtraScene = (style, dt, speed, vis, mouseOn, isLight, rgb, lightRgb, baseInk) => {
        if (style === 'aurora') {
            const cols = [
                rgb,
                isLight ? '14, 165, 233' : lightRgb,
                '99, 102, 241',
                isLight ? '13, 148, 136' : '45, 212, 191'
            ];
            const steps = 28;
            for (let b = 0; b < 4; b++) {
                const col = cols[b];
                const baseY = h * (0.20 + b * 0.16);
                const bandH = Math.max(96, h * (0.25 + (b % 2) * 0.06));
                const breathe = 0.80 + 0.20 * Math.sin(phase * (0.65 + b * 0.15) + b * 1.4);
                const al = (isLight ? 0.24 : 0.30) * vis * breathe;
                const xs = [], ys = [];
                for (let s = 0; s <= steps; s++) {
                    const u = s / steps;
                    const x = u * w;
                    let wave = Math.sin(u * (3.5 + b * 0.65) + phase * (0.58 + b * 0.13) + b * 1.2) * (24 + b * 7)
                             + Math.cos(u * (6.1 - b * 0.45) - phase * (0.42 + b * 0.10)) * 13;
                    if (mouseOn) {
                        const dx = x - mx;
                        const env = Math.exp(-(dx * dx) / Math.max(9000, w * w * 0.055));
                        wave += (my - baseY) * 0.18 * env;
                    }
                    xs.push(x);
                    ys.push(baseY + wave);
                }
                const grad = ctx.createLinearGradient(0, baseY - 48, 0, baseY + bandH);
                grad.addColorStop(0, `rgba(${col}, 0)`);
                grad.addColorStop(0.22, `rgba(${col}, ${al.toFixed(3)})`);
                grad.addColorStop(0.65, `rgba(${col}, ${(al * 0.36).toFixed(3)})`);
                grad.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = grad;
                ctx.beginPath();
                ctx.moveTo(xs[0], ys[0]);
                for (let s = 1; s <= steps; s++) ctx.lineTo(xs[s], ys[s]);
                ctx.lineTo(w, ys[steps] + bandH);
                for (let s = steps; s >= 0; s--) ctx.lineTo(xs[s], ys[s] + bandH * (0.86 + 0.14 * Math.sin(s * 0.3 + phase)));
                ctx.closePath();
                ctx.fill();

                ctx.strokeStyle = `rgba(${col}, ${Math.min(0.75, al * 1.55).toFixed(3)})`;
                ctx.lineWidth = 1.6;
                ctx.beginPath();
                ctx.moveTo(xs[0], ys[0]);
                for (let s = 1; s <= steps; s++) ctx.lineTo(xs[s], ys[s]);
                ctx.stroke();
            }
        } else if (style === 'constellation') {
            const nCount = 46;
            const linkDist = Math.min(158, Math.max(105, Math.min(w, h) * 0.24));
            const linkDist2 = linkDist * linkDist;
            const nx = [], ny = [];
            for (let i = 0; i < nCount; i++) {
                const p = pts[i];
                const dir = p.rot * 2.0;
                const spd = 9 + 12 * p.z;
                p.u = wrap(p.u + (Math.cos(dir) * dt * speed * spd) / Math.max(320, w), 0.05);
                p.v = wrap(p.v + (Math.sin(dir) * dt * speed * spd) / Math.max(240, h), 0.05);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 125, 14 * p.z);
                nx.push(px);
                ny.push(py);
            }
            ctx.lineWidth = 1.05;
            for (let i = 0; i < nCount; i++) {
                for (let j = i + 1; j < nCount; j++) {
                    const dx = nx[i] - nx[j], dy = ny[i] - ny[j];
                    const d2 = dx * dx + dy * dy;
                    if (d2 < linkDist2) {
                        const k = 1 - Math.sqrt(d2) / linkDist;
                        const la = Math.pow(k, 1.45) * (isLight ? 0.32 : 0.38) * vis;
                        ctx.strokeStyle = `rgba(${rgb}, ${la.toFixed(3)})`;
                        ctx.beginPath();
                        ctx.moveTo(nx[i], ny[i]);
                        ctx.lineTo(nx[j], ny[j]);
                        ctx.stroke();
                    }
                }
                if (mouseOn) {
                    const md = Math.hypot(nx[i] - mx, ny[i] - my);
                    const mLim = linkDist * 1.24;
                    if (md < mLim) {
                        const mk = Math.pow(1 - md / mLim, 1.25) * (isLight ? 0.52 : 0.62) * vis;
                        ctx.strokeStyle = `rgba(${isLight ? rgb : lightRgb}, ${mk.toFixed(3)})`;
                        ctx.beginPath();
                        ctx.moveTo(nx[i], ny[i]);
                        ctx.lineTo(mx, my);
                        ctx.stroke();
                    }
                }
            }
            for (let i = 0; i < nCount; i++) {
                const p = pts[i];
                const pulse = 0.72 + 0.28 * Math.sin(phase * 1.7 + p.tw);
                const col = (i % 3 === 0) ? rgb : ((i % 3 === 1) ? (isLight ? rgb : lightRgb) : baseInk);
                const al = Math.min(0.95, (isLight ? 0.74 : 0.88) * vis * pulse);
                const rad = 1.9 + (i % 4) * 0.45;
                const halo = ctx.createRadialGradient(nx[i], ny[i], 0, nx[i], ny[i], rad * 3.6);
                halo.addColorStop(0, `rgba(${col}, ${(al * 0.45).toFixed(3)})`);
                halo.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = halo;
                ctx.beginPath();
                ctx.arc(nx[i], ny[i], rad * 3.6, 0, 6.283);
                ctx.fill();
                ctx.fillStyle = `rgba(${col}, ${al.toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(nx[i], ny[i], rad, 0, 6.283);
                ctx.fill();
            }
        } else if (style === 'meteors') {
            for (let i = 20; i < 50; i++) {
                const p = pts[i];
                const tw = 0.35 + 0.65 * Math.sin(phase * (1.2 + (i % 4) * 0.3) + p.tw);
                const al = Math.max(0.06, (isLight ? 0.42 : 0.54) * tw * vis);
                ctx.fillStyle = `rgba(${i % 2 === 0 ? rgb : baseInk}, ${al.toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(p.u * w, p.v * h, 1.3 + (i % 3) * 0.45, 0, 6.283);
                ctx.fill();
            }
            const ux = -0.829, uy = 0.559;
            const travel = Math.hypot(w, h) * 0.72;
            for (let m = 0; m < 7; m++) {
                const rate = 0.24 + (m % 3) * 0.075;
                const raw = phase * rate + m * 0.143;
                const cyc = Math.floor(raw);
                const prog = raw - cyc;
                if (prog > 0.74) continue;
                const t = prog / 0.74;
                const env = Math.sin(t * Math.PI);
                const startU = 0.18 + ((m * 0.29 + cyc * 0.37) % 0.92);
                const startV = -0.08 + ((m * 0.19 + cyc * 0.23) % 0.48);
                const hx = startU * w + ux * travel * t;
                const hy = startV * h + uy * travel * t;
                const tailLen = (88 + (m % 4) * 30) * (0.65 + 0.35 * env);
                const tx0 = hx - ux * tailLen, ty0 = hy - uy * tailLen;
                const col = (m % 2 === 0) ? rgb : (isLight ? '99, 102, 241' : lightRgb);
                const headCol = isLight ? col : '255, 255, 255';
                const al = Math.min(0.96, (isLight ? 0.80 : 0.92) * env * vis);

                const tg = ctx.createLinearGradient(hx, hy, tx0, ty0);
                tg.addColorStop(0, `rgba(${headCol}, ${al.toFixed(3)})`);
                tg.addColorStop(0.32, `rgba(${col}, ${(al * 0.58).toFixed(3)})`);
                tg.addColorStop(1, `rgba(${col}, 0)`);
                ctx.strokeStyle = tg;
                ctx.lineWidth = 2.15;
                ctx.lineCap = 'round';
                ctx.beginPath();
                ctx.moveTo(tx0, ty0);
                ctx.lineTo(hx, hy);
                ctx.stroke();

                const flare = ctx.createRadialGradient(hx, hy, 0, hx, hy, 12);
                flare.addColorStop(0, `rgba(${col}, ${(al * 0.65).toFixed(3)})`);
                flare.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = flare;
                ctx.beginPath();
                ctx.arc(hx, hy, 12, 0, 6.283);
                ctx.fill();
                drawStarSparkle(hx, hy, 5.5 + (m % 3) * 1.4, headCol, al);
            }
        } else if (style === 'rain') {
            const sx = -0.174, sy = 0.985;
            for (let i = 0; i < 54; i++) {
                const p = pts[i];
                const fall = 185 + 175 * p.z;
                p.v = wrap(p.v + (dt * speed * fall) / Math.max(260, h), 0.08);
                p.u = wrap(p.u + (dt * speed * fall * sx * 0.42) / Math.max(320, w), 0.08);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 130, 26 * p.z);
                const len = (15 + 18 * p.z) * (0.78 + 0.22 * Math.min(1.6, speed || 1));
                const x0 = px - sx * len, y0 = py - sy * len;
                const col = (i % 3 === 0) ? rgb : (isLight ? '59, 130, 246' : lightRgb);
                const al = Math.min(0.88, (isLight ? 0.54 : 0.64) * vis * (0.50 + 0.50 * p.z));
                const rg = ctx.createLinearGradient(x0, y0, px, py);
                rg.addColorStop(0, `rgba(${col}, 0)`);
                rg.addColorStop(1, `rgba(${col}, ${al.toFixed(3)})`);
                ctx.strokeStyle = rg;
                ctx.lineWidth = 1.2 + p.z * 0.55;
                ctx.lineCap = 'round';
                ctx.beginPath();
                ctx.moveTo(x0, y0);
                ctx.lineTo(px, py);
                ctx.stroke();
            }
            for (let k = 0; k < 9; k++) {
                const raw = phase * (0.58 + (k % 3) * 0.16) + k * 0.111;
                const cyc = Math.floor(raw);
                const rt = raw - cyc;
                const rx = (0.08 + ((k * 0.23 + cyc * 0.31) % 0.84)) * w;
                const ry = (0.56 + ((k * 0.17 + cyc * 0.19) % 0.38)) * h;
                const rr = 4 + rt * (22 + (k % 3) * 8);
                const ra = (1 - rt) * (isLight ? 0.42 : 0.50) * vis;
                ctx.strokeStyle = `rgba(${rgb}, ${ra.toFixed(3)})`;
                ctx.lineWidth = 1.15;
                ctx.beginPath();
                ctx.ellipse(rx, ry, rr, rr * 0.30, 0, 0, 6.283);
                ctx.stroke();
            }
        } else if (style === 'waves') {
            const steps = 36;
            for (let k = 0; k < 10; k++) {
                const depth = (k + 1) / 10;
                const baseY = h * (0.30 + k * 0.064);
                const al = (isLight ? 0.36 : 0.46) * vis * (0.45 + 0.55 * depth);
                const wg = ctx.createLinearGradient(0, baseY - 30, w, baseY + 30);
                wg.addColorStop(0, `rgba(${rgb}, ${(al * 0.42).toFixed(3)})`);
                wg.addColorStop(0.35, `rgba(${isLight ? rgb : lightRgb}, ${al.toFixed(3)})`);
                wg.addColorStop(0.70, `rgba(99, 102, 241, ${(al * 0.85).toFixed(3)})`);
                wg.addColorStop(1, `rgba(${rgb}, ${(al * 0.42).toFixed(3)})`);

                ctx.beginPath();
                for (let s = 0; s <= steps; s++) {
                    const u = s / steps;
                    const x = u * w;
                    let y = baseY
                          + Math.sin(u * 5.0 + phase * 1.05 + k * 0.44) * (16 + k * 2.4)
                          + Math.cos(u * 8.2 - phase * 0.72 + k * 0.31) * 8.5;
                    if (mouseOn) {
                        const dx = x - mx;
                        const env = Math.exp(-(dx * dx) / Math.max(8000, w * w * 0.042));
                        y += (my - baseY) * 0.24 * env;
                    }
                    if (s === 0) ctx.moveTo(x, y);
                    else ctx.lineTo(x, y);
                }
                if (k % 3 === 0) {
                    ctx.strokeStyle = `rgba(${rgb}, ${(al * 0.24).toFixed(3)})`;
                    ctx.lineWidth = 4.4;
                    ctx.stroke();
                }
                ctx.strokeStyle = wg;
                ctx.lineWidth = 1.35 + depth * 0.45;
                ctx.stroke();
            }
        } else if (style === 'embers') {
            const emberWarm = isLight ? '234, 88, 12' : '251, 146, 60';
            const emberGold = isLight ? '217, 119, 6' : '253, 224, 71';
            for (let i = 0; i < 48; i++) {
                const p = pts[i];
                const rise = 30 + 42 * p.z;
                const sway = Math.sin(phase * (1.45 + (i % 4) * 0.26) + p.tw * 1.7) * (20 + 18 * p.z)
                           + Math.cos(phase * 0.75 + i) * 8;
                p.v = wrap(p.v - (dt * speed * rise) / Math.max(250, h), 0.06);
                p.u = wrap(p.u + (dt * speed * sway) / Math.max(340, w), 0.06);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 160, 30 * p.z);

                const flk = 0.42 + 0.58 * Math.pow(0.5 + 0.5 * Math.sin(phase * (3.1 + (i % 5) * 0.55) + p.tw), 1.5);
                const col = (i % 3 === 0) ? rgb : ((i % 3 === 1) ? emberWarm : emberGold);
                const al = Math.min(0.96, (isLight ? 0.80 : 0.92) * flk * vis * (0.55 + 0.45 * p.z));
                const rad = (1.8 + (i % 4) * 0.7) * (0.75 + 0.45 * flk);
                const ang = Math.atan2(-rise, sway);

                const glow = ctx.createRadialGradient(px, py, 0, px, py, rad * 5.2);
                glow.addColorStop(0, `rgba(${col}, ${(al * 0.75).toFixed(3)})`);
                glow.addColorStop(0.5, `rgba(${col}, ${(al * 0.24).toFixed(3)})`);
                glow.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = glow;
                ctx.beginPath();
                ctx.arc(px, py, rad * 5.2, 0, 6.283);
                ctx.fill();

                ctx.save();
                ctx.translate(px, py);
                ctx.rotate(ang);
                ctx.fillStyle = `rgba(${isLight ? col : '255, 251, 235'}, ${Math.min(0.98, al * 1.15).toFixed(3)})`;
                ctx.beginPath();
                ctx.ellipse(0, 0, rad * 2.1, rad * 0.85, 0, 0, 6.283);
                ctx.fill();
                ctx.restore();
            }
        } else if (style === 'prism') {
            for (let i = 0; i < 26; i++) {
                const p = pts[i];
                p.v = wrap(p.v - (dt * speed * (10 + 14 * p.z)) / Math.max(280, h), 0.10);
                p.u = wrap(p.u + Math.sin(phase * 0.52 + p.tw) * dt * 0.012 * speed * p.z, 0.10);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 165, 28 * p.z);

                const sides = (i % 3 === 0) ? 4 : ((i % 3 === 1) ? 6 : 3);
                const rad = (11 + (i % 5) * 4.2) * (0.68 + 0.48 * p.z);
                const rot = p.rot + phase * (0.30 + (i % 3) * 0.14) * (i % 2 === 0 ? 1 : -1);
                const squash = 0.52 + 0.48 * Math.abs(Math.cos(phase * 0.62 + p.tw));
                const colA = (i % 2 === 0) ? rgb : (isLight ? '14, 165, 233' : lightRgb);
                const colB = (i % 3 === 0) ? '139, 92, 246' : rgb;
                const al = (isLight ? 0.42 : 0.50) * vis * (0.58 + 0.42 * p.z);

                ctx.save();
                ctx.translate(px, py);
                ctx.rotate(rot);
                ctx.scale(1, squash);
                const pg = ctx.createLinearGradient(-rad, -rad, rad, rad);
                pg.addColorStop(0, `rgba(${colA}, ${(al * 0.62).toFixed(3)})`);
                pg.addColorStop(0.5, `rgba(255, 255, 255, ${(al * (isLight ? 0.35 : 0.22)).toFixed(3)})`);
                pg.addColorStop(1, `rgba(${colB}, ${(al * 0.46).toFixed(3)})`);

                ctx.beginPath();
                for (let s = 0; s < sides; s++) {
                    const a = (s / sides) * 6.283185;
                    const vx = Math.cos(a) * rad * (sides === 4 && s % 2 === 0 ? 1.28 : 1);
                    const vy = Math.sin(a) * rad;
                    if (s === 0) ctx.moveTo(vx, vy);
                    else ctx.lineTo(vx, vy);
                }
                ctx.closePath();
                ctx.fillStyle = pg;
                ctx.fill();
                ctx.strokeStyle = `rgba(${colA}, ${Math.min(0.88, al * 1.55).toFixed(3)})`;
                ctx.lineWidth = 1.25;
                ctx.stroke();

                ctx.strokeStyle = `rgba(255, 255, 255, ${(al * 0.55).toFixed(3)})`;
                ctx.lineWidth = 0.9;
                ctx.beginPath();
                ctx.moveTo(-rad * 0.65, 0);
                ctx.lineTo(rad * 0.65, 0);
                ctx.stroke();
                ctx.restore();
            }
        }
    };
"#;
