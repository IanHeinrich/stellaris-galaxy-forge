import { Application } from "pixi.js";
// The app's CSP forbids eval; this swaps Pixi's generated shader code for precompiled paths.
import "pixi.js/unsafe-eval";
import { drawnScale, followDisplayScale } from "./displayScale";
import { MapController } from "./MapController";
import { onMapFailure, runEach } from "./mapFailure";

/**
 * Starts the map inside `host` and returns what takes it down again. A map that can't start, draw a
 * frame or follow a store takes itself down, canvas and listeners included, then calls `onFail` once.
 */
export function mountMap(host: HTMLElement, onFail: (error: unknown) => void): () => void {
  let stopped = false;
  let ready = false;
  const cleanups: (() => void)[] = [];
  const app = new Application();

  const release = () => runEach(cleanups.splice(0).reverse());
  const stop = () => {
    if (stopped) return;
    stopped = true;
    if (ready) release();
  };
  const fail = (error: unknown) => {
    if (stopped) return;
    stop();
    onFail(error);
  };

  const start = async () => {
    await app.init({
      resizeTo: host,
      resolution: drawnScale(),
      autoDensity: true,
      background: 0x05070d,
      antialias: true,
      preference: "webgl",
      // The scenes take the canvas's pointer events themselves, and find what the pointer is on.
      eventFeatures: { move: false, globalMove: false, click: false, wheel: false },
    });
    // The scene shown says the canvas's cursor, a pan's hand among them.
    app.renderer.events.setCursor = () => {};
    ready = true;
    cleanups.push(() => app.destroy(true, { children: true }));
    if (stopped) {
      release();
      return;
    }
    host.appendChild(app.canvas);
    cleanups.push(followDisplayScale(app, host));

    // Pixi's ticker draws no further frame once one throws, so the map would stand still unsaid.
    const { ticker } = app;
    const update = ticker.update.bind(ticker);
    ticker.update = (time) => {
      try {
        update(time);
      } catch (error) {
        fail(error);
      }
    };

    // Later, so the map isn't taken down from inside a store's change or its own construction.
    cleanups.push(onMapFailure((error) => queueMicrotask(() => fail(error))));
    const controller = new MapController(app, host);
    cleanups.push(() => controller.dispose());
  };
  start().catch(fail);
  return stop;
}
