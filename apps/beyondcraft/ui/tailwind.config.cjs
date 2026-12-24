// File: apps/beyondcraft/ui/tailwind.config.cjs

const stancraftPreset = require("@stancraft/ui/tailwind-preset");

/** @type {import('tailwindcss').Config} */
module.exports = {
  presets: [stancraftPreset],
  content: [
    "./index.html",
    "./src/**/*.{ts,svelte}",
    "../../../packages/stancraft-ui/src/**/*.{ts,svelte}",
  ],
};
