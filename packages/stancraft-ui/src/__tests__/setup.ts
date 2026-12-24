// File: packages/stancraft-ui/src/__tests__/setup.ts

import "@testing-library/jest-dom";

if (typeof Element !== "undefined" && typeof Element.prototype.animate !== "function") {
  Element.prototype.animate = function animateStub(): Animation {
    return {
      cancel: () => {},
      finish: () => {},
      play: () => {},
      pause: () => {},
      reverse: () => {},
      addEventListener: () => {},
      removeEventListener: () => {},
      dispatchEvent: () => false,
      onfinish: null,
      oncancel: null,
      finished: Promise.resolve({} as Animation),
    } as unknown as Animation;
  };
}
