import rawCopyright from "../../copyright.json";

export interface CopyrightField {
  key: string;
  label: string;
  value: string;
}

export interface CopyrightInfo {
  appName: string;
  version: string;
  copyrightOwner: string;
  copyrightYear: string;
  note: string;
  fields: CopyrightField[];
}

const KNOWN_LABELS: Record<string, string> = {
  copyrightOwner: "Chủ sở hữu",
  copyrightYear: "Năm bản quyền",
  license: "Giấy phép",
  website: "Website",
  email: "Email",
  phone: "Điện thoại",
};

function normalizeString(value: unknown, fallback = ""): string {
  return typeof value === "string" ? value.trim() : fallback;
}

export function buildCopyrightInfo(
  raw: Record<string, unknown>,
): CopyrightInfo {
  const appName = normalizeString(raw.appName, "Countdown Presenter");
  const version = normalizeString(raw.version, "0.2.0");
  const copyrightOwner = normalizeString(raw.copyrightOwner);
  const copyrightYear = normalizeString(raw.copyrightYear);
  const note = normalizeString(raw.note);

  const fields: CopyrightField[] = [
    {
      key: "appName",
      label: "Phần mềm",
      value: version ? `${appName} (v${version})` : appName,
    },
  ];

  for (const [key, rawVal] of Object.entries(raw)) {
    if (key === "appName" || key === "version" || key === "note") {
      continue;
    }
    const value = normalizeString(rawVal);
    if (!value) {
      continue;
    }
    fields.push({
      key,
      label: KNOWN_LABELS[key] ?? key,
      value,
    });
  }

  return {
    appName,
    version,
    copyrightOwner,
    copyrightYear,
    note,
    fields,
  };
}

export const COPYRIGHT_INFO: CopyrightInfo = buildCopyrightInfo(
  rawCopyright as Record<string, unknown>,
);

export function formatCopyrightSummary(
  info: Pick<CopyrightInfo, "copyrightYear" | "copyrightOwner" | "version">,
): string {
  const parts: string[] = [];
  if (info.copyrightYear || info.copyrightOwner) {
    const yearPart = info.copyrightYear ? `© ${info.copyrightYear}` : "©";
    parts.push(
      info.copyrightOwner ? `${yearPart} ${info.copyrightOwner}` : yearPart,
    );
  }
  if (info.version) {
    parts.push(`v${info.version}`);
  }
  return parts.join(" · ");
}
