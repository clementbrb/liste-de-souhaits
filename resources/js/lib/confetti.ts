import confetti from 'canvas-confetti';

export function fireConfetti(): void {
    void confetti({
        particleCount: 120,
        spread: 75,
        origin: { y: 0.6 },
    });
}
