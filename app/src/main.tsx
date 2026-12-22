import React from "react";
import ReactDOM from "react-dom/client";
import { logUncaughtErrors } from "./api/appErrors";
import App from "./App";
import { bindStores } from "./store/bindStores";

logUncaughtErrors();
bindStores();
ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
