/// Runtime JS bridge injected once by [`ConnectThemeProvider`]:
/// 1. Normalizes fractional high-DPI / Android coordinates on `MouseEvent` & `PointerEvent`
///    into `i32` integers and converts `TouchList` host objects into plain `SerializedTouchPoint`
///    arrays so Dioxus 0.6 `serde_json` deserialization never drops touch or fractional pointer events.
/// 2. Coalesces bursty `touchmove` / `pointermove` / `mousemove` synchronous XHR IPCs (~12ms)
///    while preserving cached `preventDefault` / `stopPropagation` responses.
/// 3. Ensures `viewport-fit=cover` for accurate `env(safe-area-inset-*)` and gates card spotlight
///    hover tracking to mouse pointers only.
pub const RUNTIME_BRIDGE_JS: &str = r#"
(() => {
    if (!window.__cwRuntimeInit) {
        window.__cwRuntimeInit = true;

        let vp = document.querySelector('meta[name="viewport"]');
        if (!vp && document.head) {
            vp = document.createElement('meta');
            vp.name = 'viewport';
            vp.content = 'width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no, viewport-fit=cover';
            document.head.appendChild(vp);
        } else if (vp) {
            const c = vp.getAttribute('content') || '';
            if (!c.includes('viewport-fit')) {
                vp.setAttribute('content', c + ', viewport-fit=cover');
            }
        }
    }

    const patchDioxus = () => {
        const interp = window.interpreter;
        if (!interp || typeof interp.sendSerializedEvent !== 'function') return false;
        if (interp.__cwEventPatched) return true;
        interp.__cwEventPatched = true;

        const INT_KEYS = [
            'client_x', 'client_y', 'offset_x', 'offset_y',
            'page_x', 'page_y', 'screen_x', 'screen_y',
            'pointer_id', 'width', 'height', 'tilt_x', 'tilt_y', 'twist',
            'button', 'buttons', 'char_code', 'key_code', 'location', 'which'
        ];

        const safeNum = (v) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);

        const mapTouches = (list) => {
            if (!list) return [];
            if (Array.isArray(list)) return list;
            const len = typeof list.length === 'number' ? list.length : 0;
            const out = new Array(len);
            for (let i = 0; i < len; i++) {
                const t = list[i];
                if (t && typeof t.clientX === 'number') {
                    out[i] = {
                        identifier: (Math.round(safeNum(t.identifier)) | 0),
                        client_x: safeNum(t.clientX),
                        client_y: safeNum(t.clientY),
                        page_x: safeNum(t.pageX),
                        page_y: safeNum(t.pageY),
                        screen_x: safeNum(t.screenX),
                        screen_y: safeNum(t.screenY),
                        force: safeNum(t.force),
                        radius_x: safeNum(t.radiusX),
                        radius_y: safeNum(t.radiusY),
                        rotation_angle: safeNum(t.rotationAngle)
                    };
                } else {
                    out[i] = {
                        identifier: 0, client_x: 0, client_y: 0,
                        page_x: 0, page_y: 0, screen_x: 0, screen_y: 0,
                        force: 0, radius_x: 0, radius_y: 0, rotation_angle: 0
                    };
                }
            }
            return out;
        };

        const sanitize = (d) => {
            if (!d || typeof d !== 'object') return;
            for (let i = 0; i < INT_KEYS.length; i++) {
                const k = INT_KEYS[i];
                if (k in d) {
                    d[k] = (Math.round(safeNum(d[k])) | 0);
                }
            }
            if (d.mouse && typeof d.mouse === 'object') {
                sanitize(d.mouse);
            }
            if ('touches' in d) d.touches = mapTouches(d.touches);
            if ('changed_touches' in d) d.changed_touches = mapTouches(d.changed_touches);
            if ('target_touches' in d) d.target_touches = mapTouches(d.target_touches);
        };

        const origSend = interp.sendSerializedEvent.bind(interp);
        let lastMoveTs = 0;
        let lastMoveName = '';
        let lastMoveEl = -1;
        let lastTouchCount = -1;
        let lastMoveResp = { preventDefault: false, stopPropagation: false };

        interp.sendSerializedEvent = function(body) {
            if (body && body.data) {
                const nm = body.name;
                const touchLen = (nm === 'touchmove' && body.data.touches && typeof body.data.touches.length === 'number')
                    ? body.data.touches.length
                    : -1;
                if (nm === 'touchmove' || nm === 'pointermove' || nm === 'mousemove') {
                    const now = performance.now();
                    if (
                        nm === lastMoveName
                        && body.element === lastMoveEl
                        && touchLen === lastTouchCount
                        && (now - lastMoveTs) < 12.0
                    ) {
                        return lastMoveResp;
                    }
                    lastMoveTs = now;
                    lastMoveName = nm;
                    lastMoveEl = body.element;
                    lastTouchCount = touchLen;
                    sanitize(body.data);
                    const resp = origSend(body);
                    if (resp && typeof resp === 'object') {
                        lastMoveResp = resp;
                    }
                    return resp;
                }
                lastMoveTs = 0;
                lastTouchCount = -1;
                sanitize(body.data);
            }
            return origSend(body);
        };
        return true;
    };

    if (!patchDioxus()) {
        const iv = setInterval(() => {
            if (patchDioxus()) clearInterval(iv);
        }, 16);
        setTimeout(() => clearInterval(iv), 3000);
    }

    if (!window.__cwCardSpotInit) {
        window.__cwCardSpotInit = true;
        let activeCard = null, cardLeft = 0, cardTop = 0, cardDirty = true, cx = 0, cy = 0, spotRaf = 0;
        const clearSpot = () => {
            if (activeCard) {
                activeCard.removeAttribute('data-spot');
                activeCard = null;
            }
        };
        const markCardDirty = () => { cardDirty = true; };
        window.addEventListener('scroll', markCardDirty, { passive: true, capture: true });
        window.addEventListener('resize', markCardDirty, { passive: true });
        window.addEventListener('pointermove', (e) => {
            if (e.pointerType && e.pointerType !== 'mouse') return;
            const next = e.target && e.target.closest ? e.target.closest('.cw-card-interactive') : null;
            if (next !== activeCard) {
                if (activeCard) activeCard.removeAttribute('data-spot');
                activeCard = next;
                cardDirty = true;
                if (activeCard && activeCard.getAttribute('data-spot') !== 'true') {
                    activeCard.setAttribute('data-spot', 'true');
                }
            }
            if (!activeCard) return;
            cx = e.clientX; cy = e.clientY;
            if (!spotRaf) {
                spotRaf = requestAnimationFrame(() => {
                    spotRaf = 0;
                    if (!activeCard) return;
                    if (cardDirty) {
                        const r = activeCard.getBoundingClientRect();
                        cardLeft = r.left;
                        cardTop = r.top;
                        cardDirty = false;
                    }
                    activeCard.style.setProperty('--cw-spot-x', (cx - cardLeft).toFixed(1) + 'px');
                    activeCard.style.setProperty('--cw-spot-y', (cy - cardTop).toFixed(1) + 'px');
                });
            }
        }, { passive: true });
        window.addEventListener('pointerleave', clearSpot, { passive: true });
        window.addEventListener('pointerdown', (e) => {
            if (e.pointerType === 'mouse' && e.button !== 0) return;
            const btn = e.target && e.target.closest ? e.target.closest('.cw-btn:not(:disabled), .cw-icon-btn:not(:disabled)') : null;
            if (!btn) return;
            const root = btn.closest('[data-cw-reduced-motion]');
            if (root && root.getAttribute('data-cw-reduced-motion') === 'true') return;
            const r = btn.getBoundingClientRect();
            const rip = document.createElement('span');
            rip.className = 'cw-btn-ripple';
            rip.style.left = (e.clientX - r.left).toFixed(1) + 'px';
            rip.style.top = (e.clientY - r.top).toFixed(1) + 'px';
            btn.appendChild(rip);
            rip.addEventListener('animationend', () => rip.remove(), { once: true });
            setTimeout(() => { if (rip.parentNode) rip.remove(); }, 600);
        }, { passive: true });
    }
})();
"#;

#[cfg(test)]
mod tests {
    use super::RUNTIME_BRIDGE_JS;

    #[test]
    fn runtime_bridge_script_has_balanced_delimiters_and_touch_keys() {
        let js = RUNTIME_BRIDGE_JS;
        assert_eq!(js.chars().filter(|&c| c == '{').count(), js.chars().filter(|&c| c == '}').count());
        assert_eq!(js.chars().filter(|&c| c == '(').count(), js.chars().filter(|&c| c == ')').count());
        assert_eq!(js.chars().filter(|&c| c == '[').count(), js.chars().filter(|&c| c == ']').count());
        for key in [
            "sendSerializedEvent",
            "changed_touches",
            "target_touches",
            "rotation_angle",
            "viewport-fit=cover",
        ] {
            assert!(js.contains(key), "missing {key}");
        }
    }
}
