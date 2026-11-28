pub const CURSOR_FX_JS: &str = r#"
    const drawCursorFx = (mouseFx, mouseOn, reduced, dt, rawSpeed, vis, moveDist, isLight, rgb, lightRgb) => {
        const spd = reduced ? 0.35 : rawSpeed;

        for (let i = trail.length - 1; i >= 0; i--) {
            trail[i].age += dt * (1.15 + 0.35 * spd);
            if (trail[i].age >= 0.46) trail.splice(i, 1);
        }
        for (let i = ripples.length - 1; i >= 0; i--) {
            ripples[i].age += dt * (0.85 + 0.32 * spd);
            if (ripples[i].age >= ripples[i].life) ripples.splice(i, 1);
        }
        for (let i = sparks.length - 1; i >= 0; i--) {
            const s = sparks[i];
            s.age += dt * (0.95 + 0.30 * spd);
            if (s.age >= s.life) {
                sparks.splice(i, 1);
                continue;
            }
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy -= 14 * dt;
        }

        if (mouseOn && mouseFx === 'spotlight') {
            const breathe = 0.82 + 0.18 * Math.sin(phase * 2.3);
            const coreR = (54 + Math.min(22, moveDist * 0.9)) * breathe;
            const al = (isLight ? 0.24 : 0.32) * vis;
            const sheen = ctx.createRadialGradient(mx, my, 0, mx, my, coreR);
            sheen.addColorStop(0, `rgba(${isLight ? rgb : lightRgb}, ${al.toFixed(3)})`);
            sheen.addColorStop(0.55, `rgba(${rgb}, ${(al * 0.38).toFixed(3)})`);
            sheen.addColorStop(1, `rgba(${rgb}, 0)`);
            ctx.fillStyle = sheen;
            ctx.beginPath();
            ctx.arc(mx, my, coreR, 0, 6.283);
            ctx.fill();

            if (!reduced) {
                for (let k = 0; k < 3; k++) {
                    const a = phase * (1.2 + k * 0.35) + k * 2.094;
                    const rr = 18 + k * 9 + 4 * Math.sin(phase * 1.9 + k);
                    const sx = mx + Math.cos(a) * rr;
                    const sy = my + Math.sin(a) * rr * 0.78;
                    drawStarSparkle(sx, sy, 3.4 + k * 0.6, isLight ? rgb : lightRgb, al * 1.45);
                }
            }
        }

        if (mouseFx === 'trail') {
            if (mouseOn) {
                const last = trail.length ? trail[trail.length - 1] : null;
                if (!last || Math.hypot(mx - last.x, my - last.y) > 2.0) {
                    trail.push({ x: mx, y: my, age: 0 });
                    if (trail.length > 26) trail.shift();
                }
            }
            if (trail.length > 1) {
                ctx.lineCap = 'round';
                ctx.lineJoin = 'round';
                for (let i = 1; i < trail.length; i++) {
                    const p0 = trail[i - 1], p1 = trail[i];
                    const life = Math.max(0, 1 - p1.age / 0.46);
                    const frac = i / trail.length;
                    const wCore = (1.6 + 9.5 * frac * life);
                    const al = (isLight ? 0.56 : 0.68) * life * frac * vis;
                    ctx.strokeStyle = `rgba(${rgb}, ${(al * 0.38).toFixed(3)})`;
                    ctx.lineWidth = wCore * 2.35;
                    ctx.beginPath();
                    ctx.moveTo(p0.x, p0.y);
                    ctx.lineTo(p1.x, p1.y);
                    ctx.stroke();

                    ctx.strokeStyle = `rgba(${isLight ? rgb : lightRgb}, ${al.toFixed(3)})`;
                    ctx.lineWidth = wCore;
                    ctx.beginPath();
                    ctx.moveTo(p0.x, p0.y);
                    ctx.lineTo(p1.x, p1.y);
                    ctx.stroke();
                }
            }
            if (mouseOn) {
                const headAl = (isLight ? 0.68 : 0.82) * vis;
                const hg = ctx.createRadialGradient(mx, my, 0, mx, my, 24);
                hg.addColorStop(0, `rgba(${isLight ? rgb : '255, 255, 255'}, ${headAl.toFixed(3)})`);
                hg.addColorStop(0.45, `rgba(${rgb}, ${(headAl * 0.48).toFixed(3)})`);
                hg.addColorStop(1, `rgba(${rgb}, 0)`);
                ctx.fillStyle = hg;
                ctx.beginPath();
                ctx.arc(mx, my, 24, 0, 6.283);
                ctx.fill();
            }
        }

        if (mouseFx === 'ripples') {
            if (mouseOn && !reduced) {
                idlePulseTimer += dt;
                if (Math.hypot(mx - lastRippleX, my - lastRippleY) > 30) {
                    ripples.push({ x: mx, y: my, age: 0, life: 0.92, maxR: 66 + Math.min(32, moveDist * 1.3) });
                    if (ripples.length > 14) ripples.shift();
                    lastRippleX = mx; lastRippleY = my;
                    idlePulseTimer = 0;
                } else if (idlePulseTimer > 1.35) {
                    ripples.push({ x: mx, y: my, age: 0, life: 1.15, maxR: 58 });
                    if (ripples.length > 14) ripples.shift();
                    idlePulseTimer = 0;
                }
            }
            for (let i = 0; i < ripples.length; i++) {
                const r = ripples[i];
                const u = Math.min(1, r.age / r.life);
                const eased = 1 - Math.pow(1 - u, 3);
                const rad = 6 + (r.maxR - 6) * eased;
                const al = (1 - u) * (isLight ? 0.58 : 0.68) * vis;
                ctx.strokeStyle = `rgba(${rgb}, ${al.toFixed(3)})`;
                ctx.lineWidth = 1.75 * (1 - u * 0.45);
                ctx.beginPath();
                ctx.arc(r.x, r.y, rad, 0, 6.283);
                ctx.stroke();

                if (u > 0.12) {
                    ctx.strokeStyle = `rgba(${isLight ? rgb : lightRgb}, ${(al * 0.52).toFixed(3)})`;
                    ctx.lineWidth = 1.1;
                    ctx.beginPath();
                    ctx.arc(r.x, r.y, rad * 0.66, 0, 6.283);
                    ctx.stroke();
                }
            }
        }

        if (mouseFx === 'sparkles') {
            if (mouseOn && !reduced) {
                sparkCarry += moveDist * 0.16 + dt * 3.4 * spd;
                while (sparkCarry >= 1 && sparks.length < 44) {
                    sparkCarry -= 1;
                    sparkSeq = (sparkSeq + 1) % 997;
                    const ang = sparkSeq * 2.39996 + phase * 1.7;
                    const vel = 14 + (sparkSeq % 5) * 8;
                    const spread = 4 + (sparkSeq % 4) * 3.5;
                    sparks.push({
                        x: mx + Math.cos(ang) * spread,
                        y: my + Math.sin(ang) * spread,
                        vx: Math.cos(ang) * vel,
                        vy: Math.sin(ang) * vel - 10,
                        age: 0,
                        life: 0.58 + (sparkSeq % 4) * 0.13,
                        arm: 4.2 + (sparkSeq % 4) * 1.5,
                        tone: sparkSeq % 3
                    });
                }
                sparkCarry = Math.min(sparkCarry, 3);
            }
            for (let i = 0; i < sparks.length; i++) {
                const s = sparks[i];
                const env = Math.sin(Math.min(1, s.age / s.life) * Math.PI);
                const al = Math.min(0.96, (isLight ? 0.76 : 0.90) * env * vis);
                const col = s.tone === 0 ? rgb : (s.tone === 1 ? (isLight ? '99, 102, 241' : lightRgb) : (isLight ? rgb : '255, 255, 255'));
                const glow = ctx.createRadialGradient(s.x, s.y, 0, s.x, s.y, s.arm * 2.0);
                glow.addColorStop(0, `rgba(${col}, ${(al * 0.46).toFixed(3)})`);
                glow.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = glow;
                ctx.beginPath();
                ctx.arc(s.x, s.y, s.arm * 2.0, 0, 6.283);
                ctx.fill();
                drawStarSparkle(s.x, s.y, s.arm * (0.72 + 0.28 * env), col, al);
            }
        }

        if (mouseOn && mouseFx === 'orbit') {
            const centerAl = (isLight ? 0.20 : 0.26) * vis;
            const cg = ctx.createRadialGradient(mx, my, 0, mx, my, 36);
            cg.addColorStop(0, `rgba(${rgb}, ${centerAl.toFixed(3)})`);
            cg.addColorStop(1, `rgba(${rgb}, 0)`);
            ctx.fillStyle = cg;
            ctx.beginPath();
            ctx.arc(mx, my, 36, 0, 6.283);
            ctx.fill();

            for (let k = 0; k < 5; k++) {
                const dir = k % 2 === 0 ? 1 : -1;
                const orbR = (19 + k * 7.2) * (1 + Math.min(0.28, moveDist * 0.01));
                const ecc = 0.68 + (k % 3) * 0.11;
                const tilt = k * 0.62;
                const ct = Math.cos(tilt), st = Math.sin(tilt);
                const baseAng = phase * (1.85 + k * 0.34) * dir + k * 1.256;
                const col = k % 2 === 0 ? rgb : (isLight ? '99, 102, 241' : lightRgb);
                const al = Math.min(0.92, (isLight ? 0.68 : 0.82) * vis);

                ctx.lineCap = 'round';
                ctx.beginPath();
                for (let s = 0; s <= 7; s++) {
                    const a = baseAng - dir * s * 0.11;
                    const lx = Math.cos(a) * orbR, ly = Math.sin(a) * orbR * ecc;
                    const px = mx + lx * ct - ly * st;
                    const py = my + lx * st + ly * ct;
                    if (s === 0) ctx.moveTo(px, py);
                    else ctx.lineTo(px, py);
                }
                ctx.strokeStyle = `rgba(${col}, ${(al * 0.42).toFixed(3)})`;
                ctx.lineWidth = 2.0;
                ctx.stroke();

                const lx0 = Math.cos(baseAng) * orbR, ly0 = Math.sin(baseAng) * orbR * ecc;
                const sx = mx + lx0 * ct - ly0 * st;
                const sy = my + lx0 * st + ly0 * ct;
                ctx.fillStyle = `rgba(${isLight ? col : '255, 255, 255'}, ${al.toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(sx, sy, 2.4 + (k % 2) * 0.6, 0, 6.283);
                ctx.fill();
            }
        }

        if (mouseOn && mouseFx === 'field') {
            const rad = 52 + 4 * Math.sin(phase * 2.0);
            ctx.strokeStyle = `rgba(${rgb}, ${((isLight ? 0.18 : 0.22) * vis).toFixed(3)})`;
            ctx.lineWidth = 1.0;
            ctx.beginPath();
            ctx.arc(mx, my, rad, 0, 6.283);
            ctx.stroke();
        }

        drawCursorExtra(mouseFx, mouseOn, reduced, dt, spd, vis, moveDist, isLight, rgb, lightRgb);
    };
"#;
