// File: scripts/generate-icons.mjs
// Generates crisp Monochrome Industrial RGBA PNG and Windows ICO icons for StanCraft and BeyondCraft.

import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function makeChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, "ascii");
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([len, typeBuf, data, crcBuf]);
}

function encodePngRgba(width, height, pixels) {
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (stride + 1)] = 0;
    pixels.copy(raw, y * (stride + 1) + 1, y * stride, (y + 1) * stride);
  }
  const idat = zlib.deflateSync(raw, { level: 9 });
  return Buffer.concat([
    sig,
    makeChunk("IHDR", ihdr),
    makeChunk("IDAT", idat),
    makeChunk("IEND", Buffer.alloc(0)),
  ]);
}

function encodeIcoFromPngs(entries) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2); // ICO type
  header.writeUInt16LE(entries.length, 4);

  const dir = Buffer.alloc(entries.length * 16);
  let offset = 6 + dir.length;
  for (let i = 0; i < entries.length; i++) {
    const { size, png } = entries[i];
    const base = i * 16;
    dir[base] = size >= 256 ? 0 : size;
    dir[base + 1] = size >= 256 ? 0 : size;
    dir[base + 2] = 0;
    dir[base + 3] = 0;
    dir.writeUInt16LE(1, base + 4);
    dir.writeUInt16LE(32, base + 6);
    dir.writeUInt32LE(png.length, base + 8);
    dir.writeUInt32LE(offset, base + 12);
    offset += png.length;
  }
  return Buffer.concat([header, dir, ...entries.map((e) => e.png)]);
}

function renderIcon(size, variant) {
  const pixels = Buffer.alloc(size * size * 4);
  const cx = (size - 1) / 2;
  const cy = (size - 1) / 2;
  const rCorner = size * 0.22;

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const idx = (y * size + x) * 4;
      const nx = (x - cx) / (size / 2);
      const ny = (y - cy) / (size / 2);

      // Rounded square mask
      const qx = Math.max(Math.abs(x - cx) - (size / 2 - rCorner - 1), 0);
      const qy = Math.max(Math.abs(y - cy) - (size / 2 - rCorner - 1), 0);
      const dist = Math.hypot(qx, qy);
      if (dist > rCorner) {
        pixels[idx + 3] = 0;
        continue;
      }

      // Base industrial obsidian #09090B with crisp 1px zinc border
      let r = 9;
      let g = 9;
      let b = 11;
      const borderEdge = dist > rCorner - Math.max(1.2, size * 0.035);
      if (borderEdge) {
        r = 63;
        g = 63;
        b = 70;
      }

      if (variant === "stancraft") {
        // Geometric stacked industrial anvil / monolith bars
        const inOuterFrame =
          Math.abs(nx) <= 0.56 &&
          Math.abs(ny) <= 0.56 &&
          (Math.abs(nx) >= 0.42 || Math.abs(ny) >= 0.42);
        const inCenterSquare = Math.abs(nx) <= 0.22 && Math.abs(ny) <= 0.22;
        if (inOuterFrame || inCenterSquare) {
          r = 250;
          g = 250;
          b = 250;
        }
      } else {
        // BeyondCraft: Pre-Retcon Beyonder celestial compass / concentric ring + horizon slash
        const rad = Math.hypot(nx, ny);
        const onRing = Math.abs(rad - 0.52) < 0.085;
        const onCore = rad < 0.19;
        const onHorizon = Math.abs(ny) < 0.055 && Math.abs(nx) <= 0.72 && rad >= 0.26;
        if (onRing || onCore || onHorizon) {
          r = 250;
          g = 250;
          b = 250;
        }
      }

      pixels[idx] = r;
      pixels[idx + 1] = g;
      pixels[idx + 2] = b;
      pixels[idx + 3] = 255;
    }
  }
  return encodePngRgba(size, size, pixels);
}

// Both StanCraft and BeyondCraft use custom artwork in their src-tauri/icons/ directories.
// Pass --force-fallback explicitly only if you want to overwrite them with procedural placeholders.
if (!process.argv.includes("--force-fallback")) {
  console.log("Custom icons present for StanCraft and BeyondCraft; pass --force-fallback to overwrite.");
  process.exit(0);
}
for (const app of [
  { name: "stancraft", dir: "apps/stancraft/src-tauri/icons" },
  { name: "beyondcraft", dir: "apps/beyondcraft/src-tauri/icons" },
]) {
  fs.mkdirSync(app.dir, { recursive: true });
  const png32 = renderIcon(32, app.name);
  const png128 = renderIcon(128, app.name);
  const png256 = renderIcon(256, app.name);
  fs.writeFileSync(path.join(app.dir, "32x32.png"), png32);
  fs.writeFileSync(path.join(app.dir, "128x128.png"), png128);
  fs.writeFileSync(path.join(app.dir, "128x128@2x.png"), png256);
  fs.writeFileSync(path.join(app.dir, "icon.png"), png256);
  fs.writeFileSync(
    path.join(app.dir, "icon.ico"),
    encodeIcoFromPngs([
      { size: 32, png: png32 },
      { size: 128, png: png128 },
      { size: 256, png: png256 },
    ]),
  );
  console.log(`Generated icons for ${app.name} in ${app.dir}`);
}
