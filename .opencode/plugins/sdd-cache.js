import { execSync } from "child_process";
import { existsSync, readFileSync, writeFileSync, mkdirSync } from "fs";
import path from "path";
import { fileURLToPath } from "url";
import * as crypto from "crypto";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CLIENTS_DIR = path.join(process.env.HOME || "/tmp", ".opencode");
const CACHE_DIR = path.join(CLIENTS_DIR, "sdd-cache");
const PRE_SCRIPT = path.join(__dirname, "sdd-cache-pre.sh");
const POST_SCRIPT = path.join(__dirname, "sdd-cache-post.sh");

const hasDeps = () => {
  try {
    execSync("which jq curl shasum", { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
};

export const SddCache = async () => {
  mkdirSync(CACHE_DIR, { recursive: true });

  return {
    "tool.execute.before": async (input, output) => {
      if (input.tool !== "WebFetch") return;
      if (!hasDeps()) return;

      const url = output.args?.url;
      if (!url) return;

      try {
        const payload = JSON.stringify({ tool_input: { url } });
        execSync(`bash "${PRE_SCRIPT}"`, {
          input: payload,
          stdio: ["pipe", "pipe", "pipe"],
          timeout: 10000,
        });
      } catch (err) {
        if (err.status === 2 && err.stderr) {
          throw new Error(err.stderr.toString());
        }
      }
    },

    "tool.execute.after": async (input, output) => {
      if (input.tool !== "WebFetch") return;
      if (!hasDeps()) return;

      const payload = {
        tool_input: {
          url: output.args?.url,
          prompt: output.args?.prompt || "",
        },
        tool_response: output.result ?? "",
      };

      try {
        execSync(`bash "${POST_SCRIPT}"`, {
          input: JSON.stringify(payload),
          stdio: ["pipe", "pipe", "pipe"],
          timeout: 10000,
        });
      } catch {}
    },
  };
};
