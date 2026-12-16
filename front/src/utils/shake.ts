const shakeAnim = [
    { transform: "translateX(0)" },
    { transform: "translateX(5px)" },
    { transform: "translateX(-5px)" },
    { transform: "translateX(5px)" },
    { transform: "translateX(0)" },
];

const shakeTiming = {
    duration: 500,
    iterations: 1,
};

export function shake(form: HTMLFormElement, keys: Array<string>) {
    const isReduced = window.matchMedia(
        `(prefers-reduced-motion: reduce)`,
    ).matches;
    for (const key of keys) {
        const el = form.elements.namedItem(key);
        if (el instanceof HTMLInputElement) {
            if (!isReduced) el.animate(shakeAnim, shakeTiming);
        }
    }
}
