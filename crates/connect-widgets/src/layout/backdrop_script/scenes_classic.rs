pub const SCENES_CLASSIC_JS: &str = r#"
    const drawClassicScene = (style, dt, speed, vis, mouseOn, isLight, rgb, lightRgb, baseInk) => {
        if (style === 'particles') {
            for (let i = 0; i < 56; i++) {
                const p = pts[i];
                p.v = wrap(p.v - (dt * speed * (16 + 18 * p.z)) / Math.max(240, h), 0.05);
                p.u = wrap(p.u + Math.sin(phase * 0.95 + p.tw) * dt * 0.015 * speed * p.z, 0.05);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 155, 28 * p.z);
                const pulse = 0.72 + 0.28 * Math.sin(phase * 1.9 + p.tw);
                const col = (i % 3 === 1) ? lightRgb : rgb;
                const a = Math.min(0.95, (isLight ? 0.76 : 0.88) * vis * (0.55 + 0.45 * p.z) * pulse);
                const grad = ctx.createRadialGradient(px, py, 0, px, py, p.r * 4.8);
                grad.addColorStop(0, `rgba(${col}, ${(a * 0.85).toFixed(3)})`);
                grad.addColorStop(0.5, `rgba(${col}, ${(a * 0.28).toFixed(3)})`);
                grad.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = grad;
                ctx.beginPath();
                ctx.arc(px, py, p.r * 4.8, 0, 6.283);
                ctx.fill();
                ctx.fillStyle = `rgba(${isLight ? col : (i % 3 === 0 ? '255, 255, 255' : lightRgb)}, ${Math.min(0.98, a * 1.18).toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(px, py, p.r, 0, 6.283);
                ctx.fill();
            }
            return true;
        }
        if (style === 'stars') {
            const parX = mouseOn ? (mx - w * 0.5) * 0.036 : 0;
            const parY = mouseOn ? (my - h * 0.5) * 0.036 : 0;
            for (let i = 0; i < 64; i++) {
                const p = pts[i];
                p.u = wrap(p.u + (dt * speed * 3.2 * p.z) / Math.max(360, w), 0.04);
                p.v = wrap(p.v - (dt * speed * 1.8 * p.z) / Math.max(260, h), 0.04);
                const px = p.u * w + parX * p.z;
                const py = p.v * h + parY * p.z;
                let boost = 0;
                if (mouseOn) {
                    const dm = Math.hypot(px - mx, py - my);
                    if (dm < 170) boost = (1 - dm / 170) * 0.45;
                }
                const tw = 0.34 + 0.66 * Math.pow(0.5 + 0.5 * Math.sin(phase * (1.35 + (i % 5) * 0.32) + p.tw), 1.6);
                const al = Math.min(0.98, ((isLight ? 0.74 : 0.90) * tw + boost) * vis * (0.55 + p.z * 0.45));
                const col = (i % 3 === 0) ? rgb : ((i % 3 === 1) ? (isLight ? rgb : lightRgb) : baseInk);
                const arm = (4.8 + (i % 5) * 1.55) * (0.65 + p.z * 0.45) * (0.78 + tw * 0.36 + boost * 0.35);
                const halo = ctx.createRadialGradient(px, py, 0, px, py, arm * 2.1);
                halo.addColorStop(0, `rgba(${col}, ${(al * 0.48).toFixed(3)})`);
                halo.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = halo;
                ctx.beginPath();
                ctx.arc(px, py, arm * 2.1, 0, 6.283);
                ctx.fill();
                if (i % 2 === 0 || boost > 0.15) {
                    drawStarSparkle(px, py, arm, col, al);
                } else {
                    ctx.fillStyle = `rgba(${col}, ${al.toFixed(3)})`;
                    ctx.beginPath();
                    ctx.arc(px, py, Math.max(1.8, arm * 0.34), 0, 6.283);
                    ctx.fill();
                }
            }
            return true;
        }
        if (style === 'snow') {
            const snowMain = isLight ? rgb : '255, 255, 255';
            const snowAlt = isLight ? '59, 130, 246' : lightRgb;
            const breeze = Math.sin(phase * 0.38) * 18 + Math.sin(phase * 0.82) * 7;
            for (let i = 0; i < 58; i++) {
                const p = pts[i];
                const fallSpd = 26 + 48 * p.z;
                const flutter = breeze + Math.sin(phase * (1.35 + (i % 4) * 0.26) + p.tw) * (16 + 18 * p.z);
                p.v = wrap(p.v + (dt * speed * fallSpd) / Math.max(280, h), 0.08);
                p.u = wrap(p.u + (dt * speed * flutter) / Math.max(360, w), 0.08);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 165, 34 * p.z);
                const rad = (4.2 + (i % 6) * 1.65) * (0.62 + p.z * 0.52);
                const ang = p.rot + phase * (0.38 + (i % 3) * 0.16) * (i % 2 === 0 ? 1 : -1);
                const col = (i % 3 === 1) ? snowAlt : snowMain;
                const haloCol = isLight ? '255, 255, 255' : lightRgb;
                const al = Math.min(0.96, (isLight ? 0.82 : 0.92) * vis * (0.56 + 0.44 * p.z));
                drawSnowflake(px, py, rad, ang, col, haloCol, al);
            }
            return true;
        }
        if (style === 'fireflies') {
            const warmRgb = isLight ? '217, 119, 6' : '252, 211, 77';
            for (let i = 0; i < 38; i++) {
                const p = pts[i];
                const vx = Math.cos(phase * 0.65 + p.tw * 1.9) + 0.5 * Math.sin(phase * 1.1 - p.tw);
                const vy = Math.sin(phase * 0.55 + p.tw * 1.4) + 0.5 * Math.cos(phase * 0.9 + p.tw * 2.1);
                p.u = wrap(p.u + (vx * dt * speed * 16 * p.z) / Math.max(320, w), 0.06);
                p.v = wrap(p.v + (vy * dt * speed * 16 * p.z) / Math.max(240, h), 0.06);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) {
                    const dx = mx - px, dy = my - py;
                    const d = Math.hypot(dx, dy);
                    if (d < 195 && d > 4) {
                        const pull = (1 - d / 195) * 20 * p.z;
                        px += (dx / d) * pull - (dy / d) * pull * 0.6;
                        py += (dy / d) * pull + (dx / d) * pull * 0.6;
                    }
                }
                const pulse = 0.28 + 0.72 * Math.pow(0.5 + 0.5 * Math.sin(phase * 1.5 + p.tw * 2.5), 2.0);
                const col = (i % 2 === 0) ? warmRgb : rgb;
                const al = Math.min(0.96, (isLight ? 0.78 : 0.92) * pulse * vis * (0.58 + p.z * 0.42));
                const rad = p.r * (0.95 + pulse * 0.55);
                const bloom = ctx.createRadialGradient(px, py, 0, px, py, rad * 6.5);
                bloom.addColorStop(0, `rgba(${col}, ${(al * 0.92).toFixed(3)})`);
                bloom.addColorStop(0.45, `rgba(${col}, ${(al * 0.36).toFixed(3)})`);
                bloom.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = bloom;
                ctx.beginPath();
                ctx.arc(px, py, rad * 6.5, 0, 6.283);
                ctx.fill();
                ctx.fillStyle = `rgba(${isLight ? col : '255, 251, 235'}, ${Math.min(0.98, al * 1.2).toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(px, py, rad, 0, 6.283);
                ctx.fill();
            }
            return true;
        }
        if (style === 'bokeh') {
            const parX = mouseOn ? (mx - w * 0.5) * 0.048 : 0;
            const parY = mouseOn ? (my - h * 0.5) * 0.048 : 0;
            for (let i = 0; i < 26; i++) {
                const p = pts[i];
                p.v = wrap(p.v - (dt * speed * 11 * p.z) / Math.max(280, h), 0.14);
                p.u = wrap(p.u + Math.sin(phase * 0.48 + p.tw) * dt * 0.01 * speed * p.z, 0.14);
                const px = p.u * w + parX * p.z;
                const py = p.v * h + parY * p.z;
                const rad = (20 + (i % 7) * 6.8) * (0.68 + p.z * 0.52);
                const breathe = 0.78 + 0.22 * Math.sin(phase * 1.0 + p.tw);
                const col = (i % 3 === 0) ? rgb : ((i % 3 === 1) ? (isLight ? rgb : lightRgb) : '99, 102, 241');
                const al = (isLight ? 0.30 : 0.36) * vis * breathe;
                const disc = ctx.createRadialGradient(px, py, rad * 0.08, px, py, rad);
                disc.addColorStop(0, `rgba(${col}, ${(al * 0.48).toFixed(3)})`);
                disc.addColorStop(0.78, `rgba(${col}, ${al.toFixed(3)})`);
                disc.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = disc;
                ctx.beginPath();
                ctx.arc(px, py, rad, 0, 6.283);
                ctx.fill();
                ctx.strokeStyle = `rgba(${col}, ${Math.min(0.85, al * 1.75).toFixed(3)})`;
                ctx.lineWidth = 1.4;
                ctx.beginPath();
                ctx.arc(px, py, rad * 0.89, 0, 6.283);
                ctx.stroke();
            }
            return true;
        }
        if (style === 'bubbles') {
            for (let i = 0; i < 32; i++) {
                const p = pts[i];
                p.v = wrap(p.v - (dt * speed * (18 + 20 * p.z)) / Math.max(260, h), 0.08);
                p.u = wrap(p.u + Math.sin(phase * 1.25 + p.tw) * dt * 0.016 * speed * p.z, 0.08);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 155, 32 * p.z);
                const rad = (8.5 + (i % 6) * 3.6) * (0.68 + p.z * 0.48);
                const col = (i % 2 === 0) ? rgb : (isLight ? '59, 130, 246' : lightRgb);
                const al = Math.min(0.92, (isLight ? 0.56 : 0.64) * vis * (0.58 + p.z * 0.42));
                const shell = ctx.createRadialGradient(px, py, rad * 0.2, px, py, rad);
                shell.addColorStop(0, `rgba(${col}, 0.04)`);
                shell.addColorStop(0.75, `rgba(${col}, ${(al * 0.34).toFixed(3)})`);
                shell.addColorStop(1, `rgba(${col}, ${(al * 0.78).toFixed(3)})`);
                ctx.fillStyle = shell;
                ctx.beginPath();
                ctx.arc(px, py, rad, 0, 6.283);
                ctx.fill();
                ctx.strokeStyle = `rgba(${col}, ${Math.min(0.92, al * 1.15).toFixed(3)})`;
                ctx.lineWidth = 1.45;
                ctx.stroke();
                ctx.strokeStyle = `rgba(255, 255, 255, ${Math.min(0.92, al * 1.25).toFixed(3)})`;
                ctx.lineWidth = 1.75;
                ctx.beginPath();
                ctx.arc(px, py, rad * 0.67, -2.55, -1.62);
                ctx.stroke();
            }
            return true;
        }
        if (style === 'petals') {
            for (let i = 0; i < 38; i++) {
                const p = pts[i];
                p.v = wrap(p.v + (dt * speed * (18 + 22 * p.z)) / Math.max(260, h), 0.07);
                p.u = wrap(p.u + (dt * speed * (11 + 14 * Math.sin(phase * 0.75 + p.tw))) / Math.max(340, w), 0.07);
                let px = p.u * w, py = p.v * h;
                if (mouseOn) [px, py] = repel(px, py, 160, 30 * p.z);
                const len = (8.0 + (i % 5) * 1.9) * (0.70 + p.z * 0.45);
                const wid = len * 0.68;
                const rot = p.rot + phase * (0.85 + (i % 3) * 0.25) + Math.sin(phase * 1.4 + p.tw) * 0.38;
                const flip = 0.42 + 0.58 * Math.abs(Math.cos(phase * 1.3 + p.tw));
                const al = Math.min(0.94, (isLight ? 0.74 : 0.84) * vis * (0.58 + p.z * 0.42));
                ctx.save();
                ctx.translate(px, py);
                ctx.rotate(rot);
                ctx.scale(1, flip);
                const pg = ctx.createLinearGradient(0, -len, 0, len);
                pg.addColorStop(0, `rgba(${isLight ? rgb : lightRgb}, ${Math.min(0.96, al * 1.08).toFixed(3)})`);
                pg.addColorStop(1, `rgba(${rgb}, ${(al * 0.78).toFixed(3)})`);
                ctx.fillStyle = pg;
                ctx.strokeStyle = `rgba(${rgb}, ${(al * 0.45).toFixed(3)})`;
                ctx.lineWidth = 0.9;
                ctx.beginPath();
                ctx.moveTo(0, len);
                ctx.bezierCurveTo(wid, len * 0.25, wid * 0.95, -len * 0.75, wid * 0.22, -len);
                ctx.lineTo(0, -len * 0.76);
                ctx.lineTo(-wid * 0.22, -len);
                ctx.bezierCurveTo(-wid * 0.95, -len * 0.75, -wid, len * 0.25, 0, len);
                ctx.fill();
                ctx.stroke();
                ctx.restore();
            }
            return true;
        }
        return false;
    };
"#;
