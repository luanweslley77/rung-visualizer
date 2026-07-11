import { readFileSync, existsSync } from "fs";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

export const SessionStart = async ({ client }) => {
  const metaSkillPath = path.resolve(
    __dirname, "..", "skills", "using-agent-skills", "SKILL.md"
  );

  return {
    "session.created": async () => {
      if (existsSync(metaSkillPath)) {
        const content = readFileSync(metaSkillPath, "utf-8");
        await client.app.log({
          body: {
            service: "session-start",
            level: "info",
            message: `agent-skills loaded.\n\n${content}`,
          },
        });
      }
    },
  };
};
