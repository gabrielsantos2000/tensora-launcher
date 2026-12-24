import { createRoot } from "react-dom/client";
import "@fontsource-variable/inter";
import "@fontsource-variable/space-grotesk";
import "@fontsource-variable/jetbrains-mono";
import "./tokens.css";
import "./styles.css";

// A janela do aviso usa a mesma página, sem carregar o resto do app.
const notice = location.hash === "#notice";
document.documentElement.classList.toggle("notice-window", notice);
const { default: Screen } = await (notice ? import("./NoticeWindow") : import("./App"));
createRoot(document.getElementById("root")!).render(<Screen />);
