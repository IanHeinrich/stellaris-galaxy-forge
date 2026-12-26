import { useEffect } from "react";
import { useDetailsStore } from "../../../store/detailsStore";
import { useEditorStore } from "../../../store/editorStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import { useNamed } from "../../useNamed";
import { Empty } from "../parts";
import "./system.css";
import { Contents, Data, Lanes, Overview, Scripts, Source } from "./SystemTabs";

export function SystemView({ id }: { id: number }) {
  const t = useT();
  const tab = useInspectorStore((s) => s.tab);
  const detail = useEditorStore((s) => s.inspected);
  const request = useDetailsStore((s) => s.request);
  const details = useDetailsStore((s) => s.details.get(id));
  const failed = useDetailsStore((s) => s.failed.get(id));
  const version = useDetailsStore((s) => s.version);

  // The cache bumps its version when it drops what it held, and asking again is how it refills.
  useEffect(() => request([id]), [id, request, version]);

  const system = detail?.system.id === id ? detail.system : null;
  useNamed(system ? [system.star_class] : []);

  if (!detail || detail.system.id !== id)
    return <Empty>{t("system.view.loading", { id: String(id) })}</Empty>;
  switch (tab) {
    case "overview":
      return <Overview detail={detail} details={details} />;
    case "scripts":
      return <Scripts detail={detail} />;
    case "contents":
      return <Contents detail={detail} details={details} failed={failed} />;
    case "lanes":
      return <Lanes detail={detail} />;
    case "data":
      return <Data detail={detail} />;
    case "source":
      return <Source detail={detail} />;
    default:
      return tab satisfies never;
  }
}
