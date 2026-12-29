// File: apps/beyondcraft-ios/scripts/generate_content_blocker.mjs
// Converts BeyondCraft baseline_filters.txt into an Apple WebKit WKContentRuleList JSON file.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const repoRoot = path.resolve(__dirname, "..", "..", "..");
const sourceFiltersPath = path.join(
    repoRoot,
    "apps",
    "beyondcraft",
    "src-tauri",
    "resources",
    "baseline_filters.txt"
);
const outputPath = path.join(
    repoRoot,
    "apps",
    "beyondcraft-ios",
    "Resources",
    "ContentBlockerRules.json"
);

const EXEMPT_VERIFICATION_DOMAINS = [
    "challenges.cloudflare.com",
    "recaptcha.net",
    "hcaptcha.com",
    "accounts.google.com"
];

function escapeRegexLiteral(text) {
    return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function isPureAscii(text) {
    return /^[\x20-\x7E]+$/.test(text);
}

function buildRules(filterText) {
    const rules = [];
    const seenFilters = new Set();
    const cosmeticSelectors = [];

    const lines = filterText.split(/\r?\n/);
    for (const rawLine of lines) {
        const line = rawLine.trim();
        if (!line || line.startsWith("!")) {
            continue;
        }
        if (!isPureAscii(line)) {
            continue;
        }

        // Cosmetic CSS hiding rules: ##selector
        if (line.startsWith("##")) {
            const selector = line.slice(2).trim();
            if (selector && isPureAscii(selector)) {
                cosmeticSelectors.push(selector);
            }
            continue;
        }

        // Domain or domain+path rules: ||example.com^ or ||example.com/path
        if (line.startsWith("||")) {
            let body = line.slice(2);
            const hasEndCaret = body.endsWith("^");
            if (hasEndCaret) {
                body = body.slice(0, -1);
            }
            if (!body) continue;

            const slashIdx = body.indexOf("/");
            let urlFilter;
            if (slashIdx === -1) {
                const domain = body.toLowerCase();
                if (EXEMPT_VERIFICATION_DOMAINS.some((ex) => domain === ex || domain.endsWith(`.${ex}`))) {
                    continue;
                }
                urlFilter = `^https?://+([^:/]+\\.)?${escapeRegexLiteral(domain)}[:/]`;
            } else {
                const domain = body.slice(0, slashIdx).toLowerCase();
                const rest = body.slice(slashIdx);
                if (EXEMPT_VERIFICATION_DOMAINS.some((ex) => domain === ex || domain.endsWith(`.${ex}`))) {
                    continue;
                }
                urlFilter = `^https?://+([^:/]+\\.)?${escapeRegexLiteral(domain)}${escapeRegexLiteral(rest)}`;
            }

            if (seenFilters.has(urlFilter)) continue;
            seenFilters.add(urlFilter);
            rules.push({
                trigger: {
                    "url-filter": urlFilter,
                    "unless-domain": EXEMPT_VERIFICATION_DOMAINS.map((d) => `*${d}`)
                },
                action: {
                    type: "block"
                }
            });
            continue;
        }

        // Generic path rules: /ads/banner.js
        if (line.startsWith("/")) {
            const urlFilter = `^https?://+[^/]+.*${escapeRegexLiteral(line)}`;
            if (seenFilters.has(urlFilter)) continue;
            seenFilters.add(urlFilter);
            rules.push({
                trigger: {
                    "url-filter": urlFilter,
                    "load-type": ["third-party"],
                    "unless-domain": EXEMPT_VERIFICATION_DOMAINS.map((d) => `*${d}`)
                },
                action: {
                    type: "block"
                }
            });
        }
    }

    // Group cosmetic selectors into a single fast WebKit css-display-none rule.
    if (cosmeticSelectors.length > 0) {
        rules.push({
            trigger: {
                "url-filter": ".*",
                "unless-domain": EXEMPT_VERIFICATION_DOMAINS.map((d) => `*${d}`)
            },
            action: {
                type: "css-display-none",
                selector: cosmeticSelectors.join(", ")
            }
        });
    }

    return rules;
}

const rawFilters = fs.readFileSync(sourceFiltersPath, "utf8");
const rules = buildRules(rawFilters);

// Strict WebKit NFA compatibility guard: reject unsupported regex constructs.
for (const rule of rules) {
    const pattern = rule.trigger["url-filter"];
    if (!isPureAscii(pattern)) {
        throw new Error(`Non-ASCII url-filter detected: ${pattern}`);
    }
    if (/\(\?:|\(\?=|\(\?!|\\d|\\w|\{\d/.test(pattern)) {
        throw new Error(`Unsupported WebKit NFA regex syntax in: ${pattern}`);
    }
}

fs.mkdirSync(path.dirname(outputPath), { recursive: true });
fs.writeFileSync(outputPath, JSON.stringify(rules, null, 2) + "\n", "utf8");
console.log(`[BeyondCraft iOS] Generated ${rules.length} WebKit ContentBlocker rules -> ${outputPath}`);
