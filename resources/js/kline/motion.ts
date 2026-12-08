// Motion as Apple describes it in "Designing Fluid Interfaces" (WWDC 2018): springs set by a response and a damping
// ratio rather than a duration, momentum that decays like scrolling, and edges that resist instead of stopping hard.

/** How far past an edge something moves when dragged `overshoot` past it, in a space `dimension` wide. */
export function rubberband(overshoot: number, dimension: number, constant = 0.55) {
    return (overshoot * dimension * constant) / (dimension + constant * Math.abs(overshoot));
}

/** The overshoot that `rubberband` turns into `distance`, to pick up a drag where a bounce left off. */
export function unrubberband(distance: number, dimension: number, constant = 0.55) {
    const clamped = Math.min(Math.abs(distance), dimension * 0.99);

    return (Math.sign(distance) * clamped * dimension) / (constant * (dimension - clamped));
}

/** Follows a target with the motion of a spring, starting from its current value and velocity. */
export class Spring {
    velocity = 0;
    target: number;
    /** How close to the target counts as there, in the value's own units. */
    precision = 1e-3;
    private readonly stiffness: number;
    private readonly damping: number;

    /**
     * @param response Roughly how many seconds it takes to reach the target. It isn't a duration: the spring settles
     *     when it settles.
     * @param dampingRatio 1 settles without overshooting; less bounces.
     */
    constructor(
        public value: number,
        { response = 0.4, dampingRatio = 1 } = {},
    ) {
        this.target = value;
        const angular = (2 * Math.PI) / response;
        this.stiffness = angular * angular;
        this.damping = 2 * dampingRatio * angular;
    }

    /** Advances `seconds` and says whether the spring has come to rest on its target. */
    step(seconds: number) {
        // Small steps keep stiff springs stable when a frame runs long.
        const steps = Math.max(1, Math.ceil(seconds * 240));
        const dt = seconds / steps;

        for (let i = 0; i < steps; i++) {
            const acceleration = -this.stiffness * (this.value - this.target) - this.damping * this.velocity;
            this.velocity += acceleration * dt;
            this.value += this.velocity * dt;
        }

        const settled =
            Math.abs(this.value - this.target) < this.precision && Math.abs(this.velocity) < this.precision * 10;

        if (settled) {
            this.value = this.target;
            this.velocity = 0;
        }

        return settled;
    }

    /** Jumps to `value`, as when reduced motion asks for no animation. */
    snap(value: number) {
        this.value = this.target = value;
        this.velocity = 0;
    }
}

/** Momentum after a flick: the velocity falls by `rate` each millisecond, as a scroll view's does. */
export class Decay {
    constructor(
        public velocity: number,
        private readonly rate = 0.998,
        private readonly restingVelocity = 10,
    ) {}

    /** How far the next `seconds` carry the motion. */
    step(seconds: number) {
        const factor = this.rate ** (seconds * 1000);
        const distance = (this.velocity * (factor - 1)) / (1000 * Math.log(this.rate));
        this.velocity *= factor;

        return distance;
    }

    get done() {
        return Math.abs(this.velocity) < this.restingVelocity;
    }
}

export const prefersReducedMotion = () =>
    typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
