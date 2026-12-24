import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { ErrorText } from "../components/ErrorText";
import { usePreferences } from "../lib/preferences";
import { useTransientError } from "../lib/useTransientError";

type ProjectPage = "website" | "privacy" | "issues";

const PROJECT_PAGES: ProjectPage[] = ["website", "privacy", "issues"];

export function AboutSettings() {
  const { t } = usePreferences();
  const [version, setVersion] = useState("");
  const [hasProjectPages, setHasProjectPages] = useState(false);
  const { error, attempt } = useTransientError();

  useEffect(() => {
    void getVersion().then(setVersion);
    void invoke<boolean>("about_has_project_pages").then(setHasProjectPages);
  }, []);

  return (
    <section>
      <h2>{t("about.title")}</h2>
      <div className="setting-row stacked">
        <div className="setting-label">{t("about.version", { version })}</div>
        <div className="about-links">
          {hasProjectPages &&
            PROJECT_PAGES.map((page) => (
              <button key={page} className="link-button" onClick={() => attempt(invoke("about_open_page", { page }))}>
                {t(`about.${page}`)}
              </button>
            ))}
          <button className="link-button" onClick={() => attempt(invoke("about_open_licenses"))}>
            {t("about.licenses")}
          </button>
        </div>
        {error && <ErrorText error={error} />}
      </div>
      <Uninstall />
    </section>
  );
}

function Uninstall() {
  const { t } = usePreferences();
  const [asking, setAsking] = useState(false);
  const { error, attempt } = useTransientError();

  return (
    <div className="setting-row stacked">
      <div className="setting-row-line">
        <div>
          <div className="setting-label">{t("uninstall.title")}</div>
          <div className="setting-hint">{t("uninstall.hint")}</div>
        </div>
        {!asking && (
          <button className="pill-button" onClick={() => setAsking(true)}>
            {t("uninstall.start")}
          </button>
        )}
      </div>
      {asking && (
        <div className="uninstall-confirm">
          <p>{t("uninstall.confirm")}</p>
          <div className="permission-buttons">
            <button className="pill-button danger" onClick={() => attempt(invoke("uninstall"))}>
              {t("uninstall.accept")}
            </button>
            <button className="link-button" onClick={() => setAsking(false)}>
              {t("common.cancel")}
            </button>
          </div>
        </div>
      )}
      {error && <ErrorText error={error} />}
    </div>
  );
}
