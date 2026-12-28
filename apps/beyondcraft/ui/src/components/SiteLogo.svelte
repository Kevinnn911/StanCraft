<!-- File: apps/beyondcraft/ui/src/components/SiteLogo.svelte -->
<script lang="ts">
  export type KnownBrand =
    | "google"
    | "gmail"
    | "github"
    | "youtube"
    | "rust"
    | "netflix"
    | "twitch"
    | "duckduckgo"
    | "wikipedia"
    | "reddit"
    | "x"
    | "discord"
    | "spotify"
    | "stackoverflow"
    | "openai"
    | "vercel"
    | "figma"
    | "whatsapp"
    | "instagram"
    | "bing"
    | "brave"
    | null;

  export interface Props {
    url: string;
    title?: string;
    faviconUrl?: string | null;
    size?: number;
  }

  let { url, title = "", faviconUrl = null, size = 18 }: Props = $props();

  function parseHostAndOrigin(rawUrl: string): { host: string; origin: string | null } {
    try {
      const parsed = new URL(rawUrl);
      const host = parsed.hostname.toLowerCase();
      const origin =
        parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.origin : null;
      return { host, origin };
    } catch {
      return { host: "", origin: null };
    }
  }

  function matchDomain(host: string, root: string): boolean {
    return host === root || host.endsWith(`.${root}`);
  }

  function detectBrand(host: string): KnownBrand {
    if (!host) return null;
    if (host === "mail.google.com") return "gmail";
    if (matchDomain(host, "google.com") || host.startsWith("www.google.")) return "google";
    if (matchDomain(host, "github.com")) return "github";
    if (matchDomain(host, "youtube.com") || matchDomain(host, "youtu.be")) return "youtube";
    if (
      matchDomain(host, "rust-lang.org") ||
      matchDomain(host, "crates.io") ||
      matchDomain(host, "docs.rs")
    ) {
      return "rust";
    }
    if (matchDomain(host, "netflix.com")) return "netflix";
    if (matchDomain(host, "twitch.tv")) return "twitch";
    if (matchDomain(host, "duckduckgo.com")) return "duckduckgo";
    if (matchDomain(host, "wikipedia.org")) return "wikipedia";
    if (matchDomain(host, "reddit.com")) return "reddit";
    if (matchDomain(host, "x.com") || matchDomain(host, "twitter.com")) return "x";
    if (matchDomain(host, "discord.com") || matchDomain(host, "discord.gg")) return "discord";
    if (matchDomain(host, "spotify.com")) return "spotify";
    if (matchDomain(host, "stackoverflow.com")) return "stackoverflow";
    if (matchDomain(host, "chatgpt.com") || matchDomain(host, "openai.com")) return "openai";
    if (matchDomain(host, "vercel.com")) return "vercel";
    if (matchDomain(host, "figma.com")) return "figma";
    if (matchDomain(host, "whatsapp.com")) return "whatsapp";
    if (matchDomain(host, "instagram.com")) return "instagram";
    if (matchDomain(host, "bing.com")) return "bing";
    if (matchDomain(host, "brave.com")) return "brave";
    return null;
  }

  let parsed = $derived(parseHostAndOrigin(url));
  let brand = $derived(detectBrand(parsed.host));
  let resolvedFaviconSrc = $derived.by(() => {
    if (brand !== null) {
      return null;
    }
    const direct = faviconUrl?.trim();
    if (direct && (direct.startsWith("https://") || direct.startsWith("http://") || direct.startsWith("data:image/"))) {
      return direct;
    }
    return parsed.origin ? `${parsed.origin}/favicon.ico` : null;
  });

  let imgFailedSrc = $state<string | null>(null);
  let showImg = $derived(Boolean(resolvedFaviconSrc && imgFailedSrc !== resolvedFaviconSrc));
  let initial = $derived((title || parsed.host || "B").trim().charAt(0).toUpperCase());
</script>

{#if brand === "google"}
  <svg
    data-brand="google"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path
      d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"
      fill="#4285F4"
    />
    <path
      d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"
      fill="#34A853"
    />
    <path
      d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l3.66-2.84z"
      fill="#FBBC05"
    />
    <path
      d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"
      fill="#EA4335"
    />
  </svg>
{:else if brand === "gmail"}
  <svg
    data-brand="gmail"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M2 6.5V18a2 2 0 0 0 2 2h2V10.5L2 6.5z" fill="#4285F4" />
    <path d="M22 6.5V18a2 2 0 0 1-2 2h-2V10.5l4-4z" fill="#34A853" />
    <path d="M18 10.5V4.5l-6 4.5-6-4.5v6l6 4.5 6-4.5z" fill="#EA4335" />
    <path d="M2 6.5a2 2 0 0 1 3.2-1.6L6 5.5v5l-4-4z" fill="#C5221F" />
    <path d="M22 6.5a2 2 0 0 0-3.2-1.6L18 5.5v5l4-4z" fill="#FBBC05" />
  </svg>
{:else if brand === "github"}
  <svg
    data-brand="github"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="currentColor"
    aria-hidden="true"
    class="shrink-0 text-sc-fg"
  >
    <path
      fill-rule="evenodd"
      clip-rule="evenodd"
      d="M12 1.5C6.2 1.5 1.5 6.2 1.5 12c0 4.64 3.01 8.58 7.18 9.97.53.1.72-.23.72-.5 0-.25-.01-1.08-.01-1.96-2.92.63-3.54-1.24-3.54-1.24-.48-1.22-1.17-1.54-1.17-1.54-.95-.65.07-.64.07-.64 1.06.07 1.61 1.08 1.61 1.08.94 1.61 2.46 1.14 3.06.87.1-.68.37-1.14.67-1.4-2.33-.26-4.78-1.17-4.78-5.19 0-1.15.41-2.09 1.08-2.82-.11-.27-.47-1.33.1-2.78 0 0 .88-.28 2.89 1.08a10.05 10.05 0 0 1 5.26 0c2-1.36 2.88-1.08 2.88-1.08.58 1.45.22 2.51.11 2.78.67.73 1.08 1.67 1.08 2.82 0 4.03-2.46 4.92-4.8 5.18.38.33.71.97.71 1.95 0 1.41-.01 2.55-.01 2.89 0 .28.19.61.73.5A10.51 10.51 0 0 0 22.5 12C22.5 6.2 17.8 1.5 12 1.5z"
    />
  </svg>
{:else if brand === "youtube"}
  <svg
    data-brand="youtube"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path
      d="M23.5 6.2a3.01 3.01 0 0 0-2.12-2.13C19.51 3.56 12 3.56 12 3.56s-7.51 0-9.38.51A3.01 3.01 0 0 0 .5 6.2C0 8.08 0 12 0 12s0 3.92.5 5.8a3.01 3.01 0 0 0 2.12 2.13c1.87.51 9.38.51 9.38.51s7.51 0 9.38-.51a3.01 3.01 0 0 0 2.12-2.13c.5-1.88.5-5.8.5-5.8s0-3.92-.5-5.8z"
      fill="#FF0000"
    />
    <path d="M9.6 15.57 15.84 12 9.6 8.43v7.14z" fill="#FFFFFF" />
  </svg>
{:else if brand === "rust"}
  <svg
    data-brand="rust"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <circle cx="12" cy="12" r="8.2" stroke="#F74C00" stroke-width="2.1" />
    <path
      d="M12 1.4v2.3M12 20.3v2.3M1.4 12h2.3M20.3 12h2.3M4.5 4.5l1.6 1.6M17.9 17.9l1.6 1.6M19.5 4.5l-1.6 1.6M6.1 17.9l-1.6 1.6"
      stroke="#F74C00"
      stroke-width="2.1"
      stroke-linecap="round"
    />
    <path
      d="M8.5 16V8.2h4.2c1.5 0 2.5.9 2.5 2.2 0 1-.6 1.8-1.6 2.1l1.9 3.5h-2.1l-1.7-3.2H10.4V16H8.5zm1.9-4.7h2c.6 0 1-.4 1-.9s-.4-.9-1-.9h-2v1.8z"
      fill="currentColor"
      class="text-sc-fg"
    />
  </svg>
{:else if brand === "netflix"}
  <svg
    data-brand="netflix"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M5 2h3.6v20H5V2z" fill="#B20710" />
    <path d="M15.4 2H19v20h-3.6V2z" fill="#B20710" />
    <path d="M5 2h3.7l10.3 20h-3.7L5 2z" fill="#E50914" />
  </svg>
{:else if brand === "twitch"}
  <svg
    data-brand="twitch"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M4.2 2 2 5.7v14.2h4.8V23l3.1-3.1h3.4L21 12.2V2H4.2z" fill="#9146FF" />
    <path d="M19 11.4 16 14.4h-3.6l-2.6 2.6v-2.6H6.6V4h12.4v7.4z" fill="#FFFFFF" />
    <path d="M15.4 6.6h1.6v4.6h-1.6V6.6zm-4.4 0h1.6v4.6H11V6.6z" fill="#9146FF" />
  </svg>
{:else if brand === "duckduckgo"}
  <svg
    data-brand="duckduckgo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <circle cx="12" cy="12" r="10.5" fill="#DE5833" />
    <path
      d="M9 17.5c0-2.5.4-5.7 1.3-8.1.7-1.9 2.3-2.9 4.1-2.5 1.4.3 2.2 1.4 2.1 2.7-.1.9-.6 1.7-1.4 2.1 1.6.3 2.8.8 2.9 1.6.1.9-1.1 1.5-2.8 1.5-.8 0-1.6-.1-2.1-.3v3H9z"
      fill="#FFFFFF"
    />
    <circle cx="13.8" cy="9.4" r="0.9" fill="#18181B" />
    <path d="M11.6 15.8l2.5 1-2.5 1v-2z" fill="#5B9E4D" />
  </svg>
{:else if brand === "wikipedia"}
  <svg
    data-brand="wikipedia"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="currentColor"
    aria-hidden="true"
    class="shrink-0 text-sc-fg"
  >
    <path
      d="M2.2 6h3.5v.8l-1 .2 3.1 8.4 2.2-5.3-1.4-3.1-1-.2V6h4.2v.8l-1 .2 1.1 2.6 1.2-2.6-1-.2V6h3.5v.8l-1.1.2-2 4.3 1.9 4.1 3.1-8.4-1.1-.2V6h3.6v.8l-1.1.3-4.6 11.4h-.8L12 12.6l-2.6 5.9h-.8L3.4 7.1 2.2 6.8V6z"
    />
  </svg>
{:else if brand === "reddit"}
  <svg
    data-brand="reddit"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <circle cx="12" cy="12" r="10.5" fill="#FF4500" />
    <ellipse cx="12" cy="13.8" rx="5.8" ry="4" fill="#FFFFFF" />
    <circle cx="9.8" cy="13.2" r="1" fill="#FF4500" />
    <circle cx="14.2" cy="13.2" r="1" fill="#FF4500" />
    <path
      d="M12 9.8 13.3 5.5l3.1.8"
      stroke="#FFFFFF"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <circle cx="17.2" cy="6.6" r="1.2" fill="#FFFFFF" />
    <path
      d="M9.7 15.6c.7.6 1.5.8 2.3.8s1.6-.2 2.3-.8"
      stroke="#FF4500"
      stroke-width="1.1"
      stroke-linecap="round"
    />
  </svg>
{:else if brand === "x"}
  <svg
    data-brand="x"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="currentColor"
    aria-hidden="true"
    class="shrink-0 text-sc-fg"
  >
    <path
      d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231 5.45-6.231zm-1.161 17.52h1.833L7.084 4.126H5.117L17.083 19.77z"
    />
  </svg>
{:else if brand === "discord"}
  <svg
    data-brand="discord"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path
      d="M19.7 5.3A18.2 18.2 0 0 0 15.2 3.9l-.6 1.2a16.8 16.8 0 0 0-5.2 0L8.8 3.9A18.2 18.2 0 0 0 4.3 5.3C1.5 9.5.7 13.6 1.1 17.6a18.5 18.5 0 0 0 5.5 2.8l1.2-1.9c-.6-.2-1.2-.5-1.8-.9l.4-.3c3.5 1.6 7.6 1.6 11.2 0l.4.3c-.6.4-1.2.7-1.8.9l1.2 1.9a18.5 18.5 0 0 0 5.5-2.8c.5-4.7-.8-8.7-3.2-12.3z"
      fill="#5865F2"
    />
    <circle cx="8.8" cy="13.2" r="1.5" fill="#FFFFFF" />
    <circle cx="15.2" cy="13.2" r="1.5" fill="#FFFFFF" />
  </svg>
{:else if brand === "spotify"}
  <svg
    data-brand="spotify"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <circle cx="12" cy="12" r="10.5" fill="#1DB954" />
    <path
      d="M7.2 9.8c3.2-.9 6.8-.7 9.8.8M7.9 12.9c2.6-.7 5.5-.5 8 .7M8.6 15.8c2-.5 4.3-.4 6.2.5"
      stroke="#09090B"
      stroke-width="1.6"
      stroke-linecap="round"
    />
  </svg>
{:else if brand === "stackoverflow"}
  <svg
    data-brand="stackoverflow"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M5 15v6h14v-6h-2v4H7v-4H5z" fill="#A1A1AA" />
    <path
      d="M8.5 17h7v-1.8h-7V17zm.3-3.4 6.9 1.4.4-1.8-6.9-1.4-.4 1.8zm1-3.4 6.4 3 .8-1.6-6.4-3-.8 1.6zm2.1-3.1 5.4 4.5 1.2-1.4-5.4-4.5-1.2 1.4z"
      fill="#F48024"
    />
  </svg>
{:else if brand === "openai"}
  <svg
    data-brand="openai"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <circle cx="12" cy="12" r="9.5" stroke="#10A37F" stroke-width="2" />
    <path
      d="M12 6.2 17 9.1v5.8L12 17.8 7 14.9V9.1L12 6.2z"
      stroke="#10A37F"
      stroke-width="1.7"
      stroke-linejoin="round"
    />
  </svg>
{:else if brand === "vercel"}
  <svg
    data-brand="vercel"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="currentColor"
    aria-hidden="true"
    class="shrink-0 text-sc-fg"
  >
    <path d="M12 3.5 22 20.5H2L12 3.5z" />
  </svg>
{:else if brand === "figma"}
  <svg
    data-brand="figma"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M8.5 2H12v6.5H8.5a3.25 3.25 0 0 1 0-6.5z" fill="#F24E1E" />
    <path d="M12 2h3.5a3.25 3.25 0 0 1 0 6.5H12V2z" fill="#FF7262" />
    <path d="M8.5 8.5H12V15H8.5a3.25 3.25 0 0 1 0-6.5z" fill="#A259FF" />
    <circle cx="15.25" cy="11.75" r="3.25" fill="#1ABCFE" />
    <path d="M8.5 15H12v3.25A3.25 3.25 0 1 1 8.5 15z" fill="#0ACF83" />
  </svg>
{:else if brand === "whatsapp"}
  <svg
    data-brand="whatsapp"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path
      d="M12 2a9.8 9.8 0 0 0-8.4 14.8L2.5 21.5l4.9-1.1A9.8 9.8 0 1 0 12 2z"
      fill="#25D366"
    />
    <path
      d="M9.4 8.5c-.3-.5-.6-.5-.9-.5h-.7c-.3 0-.7.2-.9.6-.3.4-1.1 1.1-1.1 2.6s1.1 3 1.3 3.2c.2.2 2.2 3.4 5.4 4.6 2.6 1 3.1.8 3.7.7.6-.1 1.8-.7 2.1-1.4.3-.7.3-1.3.2-1.4-.1-.1-.3-.2-.7-.4l-1.9-.9c-.3-.1-.5-.2-.7.1-.2.3-.8 1-.9 1.2-.2.2-.3.2-.7.1-.3-.2-1.4-.5-2.6-1.6-1-.9-1.6-2-1.8-2.3-.2-.3 0-.5.1-.6l.5-.6c.2-.2.2-.3.3-.5.1-.2 0-.4 0-.5l-.8-1.9z"
      fill="#FFFFFF"
    />
  </svg>
{:else if brand === "instagram"}
  <svg
    data-brand="instagram"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <rect x="2.5" y="2.5" width="19" height="19" rx="5.5" stroke="#E1306C" stroke-width="2.1" />
    <circle cx="12" cy="12" r="4.2" stroke="#F58529" stroke-width="2" />
    <circle cx="17.2" cy="6.8" r="1.2" fill="#8134AF" />
  </svg>
{:else if brand === "bing"}
  <svg
    data-brand="bing"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M5.5 2.5 9.5 4v12.8l5.6-3.2-2.7-1.3-1.7-4.3 8.8 3.1v4.4L9.5 21.5l-4-2.2V2.5z" fill="#008373" />
  </svg>
{:else if brand === "brave"}
  <svg
    data-brand="brave"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="shrink-0"
  >
    <path d="M12 2 4 5.5v6.2c0 5 3.4 9.1 8 10.3 4.6-1.2 8-5.3 8-10.3V5.5L12 2z" fill="#FB542B" />
    <path d="M12 6.5 8 9.2l1.2 5.1L12 16.5l2.8-2.2L16 9.2 12 6.5z" fill="#FFFFFF" />
  </svg>
{:else if showImg && resolvedFaviconSrc}
  <img
    src={resolvedFaviconSrc}
    alt=""
    width={size}
    height={size}
    loading="lazy"
    decoding="async"
    referrerpolicy="no-referrer"
    onerror={() => {
      imgFailedSrc = resolvedFaviconSrc;
    }}
    class="shrink-0 rounded-sm object-contain"
    style={`width:${size}px;height:${size}px;`}
  />
{:else}
  <span class="font-mono text-xs font-semibold text-sc-fg">{initial}</span>
{/if}
