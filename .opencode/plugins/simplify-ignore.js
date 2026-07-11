import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, rmSync } from "fs";
import path from "path";
import * as crypto from "crypto";

const CACHE_DIR = path.join(
  process.env.HOME || "/tmp", ".opencode", "simplify-ignore-cache"
);

const fid = (filePath) =>
  crypto.createHash("sha1").update(filePath).digest("hex").slice(0, 16);

const blockHash = (content) =>
  crypto.createHash("sha1").update(content).digest("hex").slice(0, 8);

const START_RE = /simplify-ignore-start:?\s*(.*?)(?:\s*\*\/|\s*-->)?$/;
const END_RE = /simplify-ignore-end/;

function filterFile(src) {
  const lines = src.split("\n");
  const out = [];
  const blocks = [];
  let inBlock = false;
  let buf = "";
  let reason = "";

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];

    if (!inBlock) {
      const m = line.match(START_RE);
      if (m) {
        const endOnSameLine = END_RE.test(line);
        if (endOnSameLine) {
          const h = blockHash(line);
          const prefix = line.slice(0, line.indexOf("simplify-ignore-start"));
          const r = m[1].trim();
          blocks.push({ hash: h, content: line, reason: r, prefix });
          out.push(r ? `${prefix}BLOCK_${h}: ${r}` : `${prefix}BLOCK_${h}`);
          continue;
        }
        inBlock = true;
        buf = line;
        reason = m[1].trim();
        continue;
      }
      out.push(line);
    } else {
      buf += "\n" + line;
      if (END_RE.test(line)) {
        const h = blockHash(buf);
        const prefix = buf.slice(0, buf.indexOf("simplify-ignore-start"));
        blocks.push({ hash: h, content: buf, reason, prefix });
        out.push(reason ? `${prefix}BLOCK_${h}: ${reason}` : `${prefix}BLOCK_${h}`);
        inBlock = false;
        buf = "";
        reason = "";
      }
    }
  }

  if (inBlock && buf) {
    out.push(buf);
  }

  return { filtered: out.join("\n"), blocks };
}

function expandFile(src, blocks) {
  let result = src;
  for (const b of blocks) {
    const ph = `BLOCK_${b.hash}`;
    if (result.includes(ph)) {
      const escaped = ph.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      result = result.replace(new RegExp(escaped, "g"), b.content);
    }
  }
  return result;
}

export const SimplifyIgnore = async () => {
  mkdirSync(CACHE_DIR, { recursive: true });

  return {
    "tool.execute.before": async (input, output) => {
      if (input.tool !== "Read") return;
      const filePath = output.args?.filePath;
      if (!filePath || !existsSync(filePath)) return;

      const content = readFileSync(filePath, "utf-8");
      if (!/simplify-ignore-start/.test(content)) return;

      const id = fid(filePath);
      const bakPath = path.join(CACHE_DIR, `${id}.bak`);

      if (existsSync(bakPath)) return;

      writeFileSync(bakPath, content);
      writeFileSync(path.join(CACHE_DIR, `${id}.path`), filePath);

      const { filtered, blocks } = filterFile(content);
      if (blocks.length > 0) {
        writeFileSync(filePath, filtered, "utf-8");
        for (const b of blocks) {
          writeFileSync(path.join(CACHE_DIR, `${id}.block.${b.hash}`), b.content);
        }
      }
    },

    "tool.execute.after": async (input, output) => {
      if (input.tool !== "Edit" && input.tool !== "Write") return;
      const filePath = output.args?.filePath;
      if (!filePath || !existsSync(filePath)) return;

      const id = fid(filePath);
      const bakPath = path.join(CACHE_DIR, `${id}.bak`);
      if (!existsSync(bakPath)) return;

      const blockFiles = readdirSync(CACHE_DIR)
        .filter(f => f.startsWith(`${id}.block.`));

      if (blockFiles.length === 0) return;

      const blocks = blockFiles.map(f => ({
        hash: f.split(".").pop(),
        content: readFileSync(path.join(CACHE_DIR, f), "utf-8"),
      }));

      const current = readFileSync(filePath, "utf-8");
      const expanded = expandFile(current, blocks);

      if (expanded !== current) {
        writeFileSync(filePath, expanded, "utf-8");
        writeFileSync(bakPath, readFileSync(filePath, "utf-8"));

        const refiltered = filterFile(readFileSync(filePath, "utf-8"));
        if (refiltered.blocks.length > 0) {
          writeFileSync(filePath, refiltered.filtered, "utf-8");
          for (const b of refiltered.blocks) {
            writeFileSync(path.join(CACHE_DIR, `${id}.block.${b.hash}`), b.content);
          }
        }
      }
    },

    "session.idle": async () => {
      if (!existsSync(CACHE_DIR)) return;
      const files = readdirSync(CACHE_DIR);
      for (const f of files) {
        if (!f.endsWith(".bak")) continue;
        const id = f.slice(0, -4);
        const bakPath = path.join(CACHE_DIR, f);
        const pathFile = path.join(CACHE_DIR, `${id}.path`);
        if (existsSync(pathFile)) {
          const origPath = readFileSync(pathFile, "utf-8").trim();
          if (existsSync(origPath)) {
            writeFileSync(origPath, readFileSync(bakPath, "utf-8"), "utf-8");
          }
          rmSync(pathFile);
        }
        rmSync(bakPath);
      }
      const orphans = readdirSync(CACHE_DIR).filter(f => f.startsWith("block.") || f.startsWith("reason.") || f.startsWith("prefix.") || f.endsWith(".path"));
      for (const f of orphans) rmSync(path.join(CACHE_DIR, f));
    },
  };
};
