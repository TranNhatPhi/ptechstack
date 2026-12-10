export type SkillCategory =
  | "discovery"
  | "architecture"
  | "implementation"
  | "testing"
  | "review"
  | "verification"
  | "operations";

export interface SkillFrontmatter {
  name: string;
  version?: string;
  description: string;
  category?: SkillCategory;
  read_only?: boolean;
  allowed_tools?: string[];
  tags?: string[];
}

export interface UniversalSkill {
  frontmatter: SkillFrontmatter;
  body: string;
  references: string[];
  scripts: string[];
  schemas: string[];
  examples: string[];
}
