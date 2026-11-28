pub const CURSOR_EXTRA_JS: &str = r#"
    const drawPetalBlossom = (bx, by, rad, rot, col, coreCol, isLight, al) => {
        ctx.save();
        ctx.translate(bx, by);
        ctx.rotate(rot);
        for (let p = 0; p < 5; p++) {
            ctx.save();
            ctx.rotate(p * 1.256637);
            const pg = ctx.createRadialGradient(0, -rad * 0.35, 0, 0, -rad * 0.45, rad * 0.75);
            pg.addColorStop(0, `rgba(${coreCol}, ${(al * 0.85).toFixed(3)})`);
            pg.addColorStop(1, `rgba(${col}, ${(al * 0.38).toFixed(3)})`);
            ctx.fillStyle = pg;
            ctx.strokeStyle = `rgba(${col}, ${(al * 0.55).toFixed(3)})`;
            ctx.lineWidth = 0.85;
            ctx.beginPath();
            ctx.moveTo(0, 0);
            ctx.bezierCurveTo(rad * 0.46, -rad * 0.28, rad * 0.42, -rad * 0.92, 0, -rad);
            ctx.bezierCurveTo(-rad * 0.42, -rad * 0.92, -rad * 0.46, -rad * 0.28, 0, 0);
            ctx.fill();
            ctx.stroke();
            ctx.restore();
        }
        ctx.fillStyle = `rgba(${isLight ? coreCol : '255, 255, 255'}, ${Math.min(0.96, al * 1.15).toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(0, 0, Math.max(1.5, rad * 0.16), 0, 6.283);
        ctx.fill();
        ctx.restore();
    };

    const drawCursorExtra = (mouseFx, mouseOn, reduced, dt, spd, vis, moveDist, isLight, rgb, lightRgb) => {
        for (let i = blooms.length - 1; i >= 0; i--) {
            const b = blooms[i];
            b.age += dt * (0.78 + 0.28 * spd);
            if (b.age >= b.life) {
                blooms.splice(i, 1);
                continue;
            }
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.rot += b.spin * dt;
        }

        if (mouseFx !== 'swarm' && swarm.length > 0 && !mouseOn) {
            swarm.length = 0;
        }

        if (mouseFx === 'swarm') {
            if (mouseOn && swarm.length === 0) {
                for (let k = 0; k < 9; k++) {
                    const a = k * 0.698;
                    swarm.push({
                        x: mx + Math.cos(a) * 18,
                        y: my + Math.sin(a) * 18,
                        vx: 0,
                        vy: 0,
                        hist: []
                    });
                }
            }
            const damp = Math.exp(-dt * 5.4);
            for (let k = 0; k < swarm.length; k++) {
                const b = swarm[k];
                if (mouseOn) {
                    const rWander = 16 + (k % 3) * 10;
                    const txW = mx + Math.cos(phase * (1.55 + k * 0.21) + k * 1.4) * rWander;
                    const tyW = my + Math.sin(phase * (1.32 + k * 0.18) + k * 2.2) * rWander;
                    const pull = 16 + k * 2.1;
                    b.vx = (b.vx + (txW - b.x) * pull * dt) * damp;
                    b.vy = (b.vy + (tyW - b.y) * pull * dt) * damp;
                    b.x += b.vx * dt * (0.85 + 0.25 * spd);
                    b.y += b.vy * dt * (0.85 + 0.25 * spd);
                    b.hist.push({ x: b.x, y: b.y });
                    if (b.hist.length > 7) b.hist.shift();
                } else if (b.hist.length > 0) {
                    b.hist.shift();
                }

                const col = (k % 3 === 0) ? rgb : ((k % 3 === 1) ? (isLight ? '99, 102, 241' : lightRgb) : (isLight ? '14, 165, 233' : '255, 255, 255'));
                const al = Math.min(0.92, (isLight ? 0.72 : 0.86) * vis);
                if (b.hist.length > 1) {
                    ctx.strokeStyle = `rgba(${col}, ${(al * 0.42).toFixed(3)})`;
                    ctx.lineWidth = 1.9;
                    ctx.lineCap = 'round';
                    ctx.beginPath();
                    ctx.moveTo(b.hist[0].x, b.hist[0].y);
                    for (let s = 1; s < b.hist.length; s++) ctx.lineTo(b.hist[s].x, b.hist[s].y);
                    ctx.stroke();
                }
                if (mouseOn || b.hist.length > 0) {
                    const px = b.hist.length ? b.hist[b.hist.length - 1].x : b.x;
                    const py = b.hist.length ? b.hist[b.hist.length - 1].y : b.y;
                    const hg = ctx.createRadialGradient(px, py, 0, px, py, 9);
                    hg.addColorStop(0, `rgba(${col}, ${(al * 0.72).toFixed(3)})`);
                    hg.addColorStop(1, `rgba(${col}, 0)`);
                    ctx.fillStyle = hg;
                    ctx.beginPath();
                    ctx.arc(px, py, 9, 0, 6.283);
                    ctx.fill();
                    ctx.fillStyle = `rgba(${isLight ? col : '255, 255, 255'}, ${al.toFixed(3)})`;
                    ctx.beginPath();
                    ctx.arc(px, py, 2.2, 0, 6.283);
                    ctx.fill();
                }
            }
        }

        if (mouseOn && mouseFx === 'vortex') {
            const coreG = ctx.createRadialGradient(mx, my, 0, mx, my, 32);
            coreG.addColorStop(0, `rgba(${rgb}, ${((isLight ? 0.24 : 0.32) * vis).toFixed(3)})`);
            coreG.addColorStop(1, `rgba(${rgb}, 0)`);
            ctx.fillStyle = coreG;
            ctx.beginPath();
            ctx.arc(mx, my, 32, 0, 6.283);
            ctx.fill();

            ctx.lineCap = 'round';
            for (let k = 0; k < 16; k++) {
                const u = (phase * 0.72 + k / 16) % 1;
                const env = Math.sin(u * Math.PI);
                const col = (k % 2 === 0) ? rgb : (isLight ? '99, 102, 241' : lightRgb);
                const al = Math.min(0.92, (isLight ? 0.68 : 0.82) * env * vis);
                ctx.beginPath();
                let headX = mx, headY = my;
                for (let s = 0; s <= 5; s++) {
                    const us = Math.max(0, u - s * 0.032);
                    const rad = (1 - us) * (58 + (k % 3) * 8) + 4;
                    const ang = k * 2.39996 + phase * 1.9 + us * 3.6;
                    const px = mx + Math.cos(ang) * rad;
                    const py = my + Math.sin(ang) * rad;
                    if (s === 0) { headX = px; headY = py; ctx.moveTo(px, py); }
                    else ctx.lineTo(px, py);
                }
                ctx.strokeStyle = `rgba(${col}, ${(al * 0.56).toFixed(3)})`;
                ctx.lineWidth = 1.85;
                ctx.stroke();

                ctx.fillStyle = `rgba(${isLight ? col : '255, 255, 255'}, ${al.toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(headX, headY, 2.0, 0, 6.283);
                ctx.fill();
            }
        }

        if (mouseFx === 'bloom') {
            if (mouseOn && !reduced) {
                bloomIdleTimer += dt;
                if (Math.hypot(mx - lastBloomX, my - lastBloomY) > 26 || bloomIdleTimer > 1.15) {
                    sparkSeq = (sparkSeq + 1) % 997;
                    const ang = sparkSeq * 2.39996;
                    blooms.push({
                        x: mx + Math.cos(ang) * 5,
                        y: my + Math.sin(ang) * 5,
                        vx: Math.cos(ang) * 11,
                        vy: Math.sin(ang) * 11 - 9,
                        age: 0,
                        life: 0.95 + (sparkSeq % 3) * 0.16,
                        maxR: 10.5 + (sparkSeq % 4) * 2.6,
                        rot: ang,
                        spin: (sparkSeq % 2 === 0 ? 1 : -1) * (0.8 + (sparkSeq % 3) * 0.35),
                        tone: sparkSeq % 2
                    });
                    if (blooms.length > 18) blooms.shift();
                    lastBloomX = mx; lastBloomY = my;
                    bloomIdleTimer = 0;
                }
            }
            for (let i = 0; i < blooms.length; i++) {
                const b = blooms[i];
                const u = Math.min(1, b.age / b.life);
                const open = 0.35 + 0.65 * (1 - Math.pow(1 - u, 2.4));
                const env = Math.sin(u * Math.PI);
                const al = Math.min(0.92, (isLight ? 0.72 : 0.84) * env * vis);
                const col = b.tone === 0 ? rgb : (isLight ? '139, 92, 246' : lightRgb);
                const coreCol = isLight ? rgb : lightRgb;
                drawPetalBlossom(b.x, b.y, b.maxR * open, b.rot, col, coreCol, isLight, al);
            }
        }

        if (mouseOn && mouseFx === 'halo') {
            const breathe = 0.94 + 0.06 * Math.sin(phase * 2.6);
            const rOut = (34 + Math.min(14, moveDist * 0.45)) * breathe;
            const rIn = rOut * 0.64;
            const al = Math.min(0.92, (isLight ? 0.68 : 0.82) * vis);

            const cg = ctx.createRadialGradient(mx, my, 0, mx, my, rOut * 1.15);
            cg.addColorStop(0, `rgba(${rgb}, ${(al * 0.24).toFixed(3)})`);
            cg.addColorStop(1, `rgba(${rgb}, 0)`);
            ctx.fillStyle = cg;
            ctx.beginPath();
            ctx.arc(mx, my, rOut * 1.15, 0, 6.283);
            ctx.fill();

            ctx.lineCap = 'round';
            ctx.strokeStyle = `rgba(${rgb}, ${(al * 0.78).toFixed(3)})`;
            ctx.lineWidth = 1.75;
            for (let s = 0; s < 3; s++) {
                const a0 = phase * 1.45 + s * 2.0944;
                ctx.beginPath();
                ctx.arc(mx, my, rOut, a0, a0 + 1.18);
                ctx.stroke();
                const tx0 = mx + Math.cos(a0 + 1.18) * rOut;
                const ty0 = my + Math.sin(a0 + 1.18) * rOut;
                drawStarSparkle(tx0, ty0, 4.2, isLight ? rgb : lightRgb, al * 0.95);
            }

            ctx.strokeStyle = `rgba(${isLight ? '99, 102, 241' : lightRgb}, ${(al * 0.62).toFixed(3)})`;
            ctx.lineWidth = 1.35;
            for (let s = 0; s < 2; s++) {
                const a1 = -phase * 2.05 + s * 3.1416;
                ctx.beginPath();
                ctx.arc(mx, my, rIn, a1, a1 + 1.65);
                ctx.stroke();
            }
        }

        drawCursorParticles(mouseFx, mouseOn, reduced, dt, spd, vis, moveDist, isLight, rgb, lightRgb);
    };
"#;
