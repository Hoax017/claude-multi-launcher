import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

/** Delay before a tooltip shows, in ms. */
const SHOW_DELAY = 350;
/** Minimum gap between the tooltip and the window edges, in px. */
const EDGE = 8;
/** Gap between the tooltip and its element, in px. */
const GAP = 6;

interface Tip {
  text: string;
  rect: DOMRect;
}

function tipTarget(node: EventTarget | null): HTMLElement | null {
  return node instanceof Element ? (node.closest("[data-tip]") as HTMLElement | null) : null;
}

/**
 * Styled tooltips for the whole window, in place of native `title` ones.
 * Any element with a non-empty `data-tip` attribute gets one on hover or
 * keyboard focus. Mount it once per window. The tooltip is fixed-positioned
 * in a portal, so scrolling or `overflow: hidden` containers never clip it,
 * and it is kept inside the window.
 */
export function TooltipLayer() {
  const [tip, setTip] = useState<Tip | null>(null);
  const [pos, setPos] = useState<{ left: number; top: number } | null>(null);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let timer: number | undefined;
    let current: HTMLElement | null = null;

    const hide = () => {
      window.clearTimeout(timer);
      current = null;
      setTip(null);
    };
    const show = (el: HTMLElement | null) => {
      if (el === current) return;
      window.clearTimeout(timer);
      current = el;
      const text = el?.dataset.tip?.trim();
      if (!el || !text) {
        setTip(null);
        return;
      }
      timer = window.setTimeout(() => {
        if (current === el && el.isConnected) setTip({ text, rect: el.getBoundingClientRect() });
      }, SHOW_DELAY);
    };

    const onOver = (e: PointerEvent) => show(tipTarget(e.target));
    const onOut = (e: PointerEvent) => {
      if (!tipTarget(e.relatedTarget)) hide();
    };
    const onFocus = (e: FocusEvent) => {
      const el = tipTarget(e.target);
      if (el && (e.target as Element).matches(":focus-visible")) show(el);
    };

    document.addEventListener("pointerover", onOver);
    document.addEventListener("pointerout", onOut);
    document.addEventListener("focusin", onFocus);
    document.addEventListener("focusout", hide);
    document.addEventListener("pointerdown", hide, true);
    document.addEventListener("keydown", hide, true);
    window.addEventListener("scroll", hide, true);
    window.addEventListener("blur", hide);
    return () => {
      window.clearTimeout(timer);
      document.removeEventListener("pointerover", onOver);
      document.removeEventListener("pointerout", onOut);
      document.removeEventListener("focusin", onFocus);
      document.removeEventListener("focusout", hide);
      document.removeEventListener("pointerdown", hide, true);
      document.removeEventListener("keydown", hide, true);
      window.removeEventListener("scroll", hide, true);
      window.removeEventListener("blur", hide);
    };
  }, []);

  // Above the element, centered, kept inside the window; below if no room.
  useLayoutEffect(() => {
    if (!tip || !ref.current) {
      setPos(null);
      return;
    }
    const { width, height } = ref.current.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const center = tip.rect.left + tip.rect.width / 2;
    const left = Math.min(Math.max(center - width / 2, EDGE), Math.max(EDGE, vw - width - EDGE));
    let top = tip.rect.top - height - GAP;
    if (top < EDGE) top = Math.min(tip.rect.bottom + GAP, vh - height - EDGE);
    setPos({ left, top });
  }, [tip]);

  if (!tip) return null;
  return createPortal(
    <div
      ref={ref}
      role="tooltip"
      style={{ left: pos?.left ?? 0, top: pos?.top ?? 0, visibility: pos ? "visible" : "hidden" }}
      className="tooltip-pop pointer-events-none fixed z-[100] max-w-[min(20rem,calc(100vw-16px))] whitespace-pre-line rounded-md bg-neutral-800 px-2 py-1 text-[11px] font-medium leading-snug text-neutral-100 shadow-lg ring-1 ring-neutral-700 [overflow-wrap:anywhere]"
    >
      {tip.text}
    </div>,
    document.body
  );
}

export default TooltipLayer;
