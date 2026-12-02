import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import App from "./App";
import { TrayPopup } from "./components/TrayPopup";
import { TooltipLayer } from "./components/Tooltip";
import { isWindows } from "./lib/platform";

const isTrayPopup = new URLSearchParams(window.location.search).get("view") === "tray";
document.documentElement.classList.add(isTrayPopup ? "tray-popup" : "main-window");
if (isWindows) document.documentElement.classList.add("os-windows");

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {isTrayPopup ? <TrayPopup /> : <App />}
    <TooltipLayer />
  </StrictMode>
);
