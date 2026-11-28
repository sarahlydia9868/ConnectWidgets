pub const CURSOR_PARTICLES_JS: &str = r#"
    const drawCursorParticles = (mouseFx, mouseOn, reduced, dt, spd, vis, moveDist, isLight, rgb, lightRgb) => {
        const isEmitter = mouseFx === 'snow' || mouseFx === 'petals' || mouseFx === 'bubbles' || mouseFx === 'embers';
        if (mouseOn && !reduced && isEmitter) {
            const rate = mouseFx === 'embers' ? 4.4 : 2.9;
            cPartCarry += moveDist * 0.13 + dt * rate * spd;
            while (cPartCarry >= 1 && cParticles.length < 44) {
                cPartCarry -= 1;
                sparkSeq = (sparkSeq + 1) % 997;
                const ang = sparkSeq * 2.39996;
                const spread = 4 + (sparkSeq % 5) * 3.2;
                const side = Math.cos(ang) * (12 + (sparkSeq % 4) * 6);
                let vy = 26 + (sparkSeq % 4) * 9;
                let life = 1.05 + (sparkSeq % 4) * 0.18;
                let sz = 5.0 + (sparkSeq % 4) * 1.6;
                if (mouseFx === 'bubbles') {
                    vy = -(28 + (sparkSeq % 4) * 10);
                    sz = 5.5 + (sparkSeq % 5) * 2.1;
                } else if (mouseFx === 'embers') {
                    vy = -(36 + (sparkSeq % 5) * 12);
                    life = 0.72 + (sparkSeq % 4) * 0.14;
                    sz = 2.0 + (sparkSeq % 3) * 0.8;
                } else if (mouseFx === 'petals') {
                    vy = 22 + (sparkSeq % 4) * 8;
                    sz = 6.2 + (sparkSeq % 4) * 1.6;
                }
                cParticles.push({
                    kind: mouseFx,
                    x: mx + Math.cos(ang) * spread,
                    y: my + Math.sin(ang) * spread,
                    vx: side,
                    vy,
                    age: 0,
                    life,
                    sz,
                    rot: ang,
                    spin: (sparkSeq % 2 === 0 ? 1 : -1) * (1.1 + (sparkSeq % 3) * 0.45),
                    seed: sparkSeq * 0.73
                });
            }
            cPartCarry = Math.min(cPartCarry, 3);
        }

        for (let i = cParticles.length - 1; i >= 0; i--) {
            const p = cParticles[i];
            p.age += dt * (0.85 + 0.25 * spd);
            if (p.age >= p.life) {
                cParticles.splice(i, 1);
                continue;
            }
            const sway = Math.sin(phase * 2.4 + p.seed) * 16;
            p.x += (p.vx + sway) * dt;
            p.y += p.vy * dt;
            p.rot += p.spin * dt;
            if (p.kind === 'embers') p.vy -= 18 * dt;

            const u = Math.min(1, p.age / p.life);
            const env = Math.sin(u * Math.PI);

            if (p.kind === 'snow') {
                const col = (i % 2 === 0) ? (isLight ? rgb : '255, 255, 255') : (isLight ? '59, 130, 246' : lightRgb);
                const haloCol = isLight ? '255, 255, 255' : lightRgb;
                const al = Math.min(0.95, (isLight ? 0.82 : 0.92) * env * vis);
                drawSnowflake(p.x, p.y, p.sz, p.rot, col, haloCol, al);
            } else if (p.kind === 'petals') {
                const len = p.sz;
                const wid = len * 0.68;
                const flip = 0.42 + 0.58 * Math.abs(Math.cos(p.age * 3.1 + p.seed));
                const al = Math.min(0.92, (isLight ? 0.78 : 0.86) * env * vis);
                ctx.save();
                ctx.translate(p.x, p.y);
                ctx.rotate(p.rot);
                ctx.scale(1, flip);
                const pg = ctx.createLinearGradient(0, -len, 0, len);
                pg.addColorStop(0, `rgba(${isLight ? rgb : lightRgb}, ${Math.min(0.96, al * 1.08).toFixed(3)})`);
                pg.addColorStop(1, `rgba(${rgb}, ${(al * 0.78).toFixed(3)})`);
                ctx.fillStyle = pg;
                ctx.strokeStyle = `rgba(${rgb}, ${(al * 0.48).toFixed(3)})`;
                ctx.lineWidth = 0.85;
                ctx.beginPath();
                ctx.moveTo(0, len);
                ctx.bezierCurveTo(wid, len * 0.25, wid * 0.95, -len * 0.75, wid * 0.22, -len);
                ctx.lineTo(0, -len * 0.76);
                ctx.lineTo(-wid * 0.22, -len);
                ctx.bezierCurveTo(-wid * 0.95, -len * 0.75, -wid, len * 0.25, 0, len);
                ctx.fill();
                ctx.stroke();
                ctx.restore();
            } else if (p.kind === 'bubbles') {
                const rad = p.sz * (0.65 + 0.35 * (1 - Math.pow(1 - u, 2)));
                const col = (i % 2 === 0) ? rgb : (isLight ? '59, 130, 246' : lightRgb);
                const al = Math.min(0.90, (isLight ? 0.62 : 0.72) * env * vis);
                const shell = ctx.createRadialGradient(p.x, p.y, rad * 0.18, p.x, p.y, rad);
                shell.addColorStop(0, `rgba(${col}, 0.04)`);
                shell.addColorStop(0.75, `rgba(${col}, ${(al * 0.34).toFixed(3)})`);
                shell.addColorStop(1, `rgba(${col}, ${(al * 0.78).toFixed(3)})`);
                ctx.fillStyle = shell;
                ctx.beginPath();
                ctx.arc(p.x, p.y, rad, 0, 6.283);
                ctx.fill();
                ctx.strokeStyle = `rgba(${col}, ${Math.min(0.92, al * 1.15).toFixed(3)})`;
                ctx.lineWidth = 1.25;
                ctx.stroke();
                ctx.strokeStyle = `rgba(255, 255, 255, ${Math.min(0.92, al * 1.25).toFixed(3)})`;
                ctx.lineWidth = 1.45;
                ctx.beginPath();
                ctx.arc(p.x, p.y, rad * 0.66, -2.55, -1.62);
                ctx.stroke();
            } else if (p.kind === 'embers') {
                const warm = isLight ? '234, 88, 12' : '251, 146, 60';
                const gold = isLight ? '217, 119, 6' : '253, 224, 71';
                const col = (i % 3 === 0) ? rgb : ((i % 2 === 0) ? warm : gold);
                const al = Math.min(0.96, (isLight ? 0.82 : 0.92) * env * vis);
                const glow = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, p.sz * 4.8);
                glow.addColorStop(0, `rgba(${col}, ${(al * 0.78).toFixed(3)})`);
                glow.addColorStop(1, `rgba(${col}, 0)`);
                ctx.fillStyle = glow;
                ctx.beginPath();
                ctx.arc(p.x, p.y, p.sz * 4.8, 0, 6.283);
                ctx.fill();
                ctx.fillStyle = `rgba(${isLight ? col : '255, 251, 235'}, ${Math.min(0.98, al * 1.15).toFixed(3)})`;
                ctx.beginPath();
                ctx.arc(p.x, p.y, p.sz, 0, 6.283);
                ctx.fill();
            }
        }
    };
"#;
