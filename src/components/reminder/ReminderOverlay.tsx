import React, { lazy, Suspense, useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { getCurrentWebviewWindow, WebviewWindow } from "@tauri-apps/api/webviewWindow";
import toast, { Toaster } from "react-hot-toast";
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import * as path from "@tauri-apps/api/path";
import { Progress } from "../ui/progress";
import CurrentTime from "../CurrentTime";
import ScreenOnTime from "../ScreenOnTime";
import { Button } from "../ui/button";
import { ChevronsRight, CloudDownload, FastForward, Hourglass, Lock } from "lucide-react";
import { CountdownNumerals } from "./CountdownNumerals";
import { EdgeDialTimer } from "./EdgeDialTimer";
import { VerticalBarTimer } from "./VerticalBarTimer";
import {
  barDigitSize,
  circleDigitSize,
  circleRingSize,
  dialDigitSize,
  messageSize,
  metaSize,
  splashSize,
  verticalDigitSize,
} from "./timerLayout";
import {
  formatClock,
  isTimerStyle,
  loadTimerStyle,
  useViewportSize,
  type TimerStyle,
} from "./timerStyle";

const TodayTodoTasks = lazy(() =>
  import("../TodayTodoTasks").then((module) => ({
    default: module.TodayTodoTasks,
  })),
);

/** Double-Escape skip: second press must land within this window. */
const ESCAPE_SKIP_WINDOW_MS = 1500;
const ESCAPE_HINT_ID = "escape-skip-hint";
const LOCK_CONFIRM_WINDOW_MS = 1500;
const LOCK_HINT_ID = "lock-screen-hint";

type WindowConfig = {
  reminderText?: string;
  isStrictMode?: boolean;
  timerStyle?: string;
  durationSecs?: number;
  screenTimeHours?: number;
  screenTimeMinutes?: number;
  isUpdateAvailable?: boolean;
};

function parseWindowConfig(): WindowConfig {
  try {
    const params = new URLSearchParams(window.location.search);
    const raw = params.get("config");
    if (!raw) return {};
    return JSON.parse(raw) as WindowConfig;
  } catch {
    return {};
  }
}

/**
 * Break overlay on the primary monitor (timer, skip, todos).
 * Scheduling lives in Rust (`skip_reminder`, etc.).
 */
const ReminderOverlay: React.FC<{ isPremium: boolean }> = ({ isPremium }) => {
  const { t } = useTranslation();
  const [timeLeft, setTimeLeft] = useState<number>(20);
  const [reminderDuration, setReminderDuration] = useState<number>(20);
  const [reminderText, setReminderText] = useState<string>("");
  const [isStrictMode, setIsStrictMode] = useState<boolean>(false);
  const [timerStyle, setTimerStyle] = useState<TimerStyle>("circle");
  const [screenTime, setScreenTime] = useState({ hours: 0, minutes: 0 });
  const [isLoading, setIsLoading] = useState<boolean>(true);
  const [countdownStarted, setCountdownStarted] = useState<boolean>(false);
  const [canSnooze, setCanSnooze] = useState(true);
  const [skipStats, setSkipStats] = useState<{
    snoozesSession: number;
    snoozesAllowedPerSession: number;
    snoozesToday: number;
    snoozesAllowedPerDay: number;
  } | null>(null);
  const { width: vw, height: vh } = useViewportSize();

  const finishBreak = async (snoozed: boolean) => {
    const currentWin = getCurrentWebviewWindow();

    try {
      await invoke("skip_reminder", { snoozed });
    } catch (error) {
      console.error("[ReminderOverlay] skip_reminder failed:", error);
      if (snoozed) {
        toast.error(t("reminderOverlay.snoozeLimit"), {
          duration: 2500,
          position: "bottom-right",
        });
      }
      return;
    }

    const closePromises: Promise<void>[] = [];
    for (let i = 0; i < 10; i++) {
      const windowLabel = `reminder_monitor_${i}`;
      closePromises.push(
        (async () => {
          try {
            const win = await WebviewWindow.getByLabel(windowLabel);
            if (win && win.label !== currentWin.label) {
              await win.close();
            }
          } catch {
            // window not present
          }
        })(),
      );
    }

    await Promise.allSettled(closePromises);

    try {
      await currentWin.close();
    } catch (error) {
      console.error("[ReminderOverlay] close failed:", error);
    }
  };

  const handleSnooze = () => finishBreak(true);
  const handleBreakComplete = () => finishBreak(false);

  // Double-Escape to skip — see docs/escape-to-skip.md for the full spec.
  // The shortcut mirrors the skip button's permission exactly: it is only
  // armed while skipping is allowed (`!isStrictMode && canSnooze`), so in
  // Strict Mode, or once the snooze limit is reached, Escape does nothing.
  // First press shows a hint toast; a second press inside the window
  // snoozes/skips exactly like the button. Held-key repeats and
  // modified presses (Ctrl/Cmd/Alt) are ignored, and a finishing guard
  // prevents double-invoking `skip_reminder`.
  const escapeArmedRef = useRef(false);
  const escapeTimerRef = useRef<number | null>(null);
  const finishingRef = useRef(false);
  const finishBreakRef = useRef(finishBreak);
  useEffect(() => {
    finishBreakRef.current = finishBreak;
  });

  const disarmEscape = useCallback(() => {
    if (escapeTimerRef.current !== null) {
      window.clearTimeout(escapeTimerRef.current);
      escapeTimerRef.current = null;
    }
    escapeArmedRef.current = false;
    toast.dismiss(ESCAPE_HINT_ID);
  }, []);

  const armEscape = useCallback(() => {
    if (escapeTimerRef.current !== null) {
      window.clearTimeout(escapeTimerRef.current);
    }
    escapeArmedRef.current = true;
    toast(t("reminderOverlay.pressEscapeAgain"), {
      id: ESCAPE_HINT_ID,
      duration: ESCAPE_SKIP_WINDOW_MS,
      position: "bottom-center",
      style: {
        background: "rgba(20, 20, 24, 0.92)",
        color: "#fff",
        fontFamily: '"Quicksand Variable", "Quicksand", sans-serif',
        fontWeight: 600,
      },
    });
    escapeTimerRef.current = window.setTimeout(
      disarmEscape,
      ESCAPE_SKIP_WINDOW_MS,
    );
  }, [t, disarmEscape]);

  // Shared by the Escape key and the keyboard icon button beside Skip:
  // first activation arms + shows the hint, second activation inside the
  // window confirms the skip through the normal finish path.
  const activateEscapeSkip = useCallback(() => {
    if (!countdownStarted || finishingRef.current) return;
    if (escapeArmedRef.current) {
      finishingRef.current = true;
      disarmEscape();
      void finishBreakRef.current(true);
      return;
    }
    armEscape();
  }, [countdownStarted, armEscape, disarmEscape]);

  useEffect(() => {
    if (!countdownStarted || isStrictMode || !canSnooze) return;

    const onKeyDown = (event: KeyboardEvent) => {
      if (
        event.key !== "Escape" ||
        event.repeat ||
        event.metaKey ||
        event.ctrlKey ||
        event.altKey
      ) {
        return;
      }
      activateEscapeSkip();
    };

    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      if (escapeTimerRef.current !== null) {
        window.clearTimeout(escapeTimerRef.current);
        escapeTimerRef.current = null;
      }
      toast.dismiss(ESCAPE_HINT_ID);
    };
  }, [countdownStarted, isStrictMode, canSnooze, activateEscapeSkip]);

  // Lock-screen button beside Skip — see docs/lock-screen.md. Unlike the
  // Escape shortcut, locking is NOT gated by Strict Mode / snooze rules:
  // locking the screen respects the break instead of escaping it, so it
  // stays available whenever a break is running. Same two-step confirm
  // shape (first click arms + hints, second click inside the window
  // locks), but with fully separate state — Escape never confirms a lock
  // and the lock button never skips.
  const lockArmedRef = useRef(false);
  const lockTimerRef = useRef<number | null>(null);
  const lockInFlightRef = useRef(false);

  const disarmLock = useCallback(() => {
    if (lockTimerRef.current !== null) {
      window.clearTimeout(lockTimerRef.current);
      lockTimerRef.current = null;
    }
    lockArmedRef.current = false;
    toast.dismiss(LOCK_HINT_ID);
  }, []);

  const activateLockScreen = useCallback(async () => {
    if (!countdownStarted || lockInFlightRef.current) return;
    if (lockArmedRef.current) {
      lockInFlightRef.current = true;
      disarmLock();
      try {
        await invoke("lock_screen");
      } catch (error) {
        console.error("[ReminderOverlay] lock_screen failed:", error);
        toast.error(t("reminderOverlay.lockScreenFailed"), {
          duration: 3000,
        });
      } finally {
        lockInFlightRef.current = false;
      }
      return;
    }
    lockArmedRef.current = true;
    toast(t("reminderOverlay.pressLockAgain"), {
      id: LOCK_HINT_ID,
      duration: LOCK_CONFIRM_WINDOW_MS,
      position: "bottom-center",
      style: {
        background: "rgba(20, 20, 24, 0.92)",
        color: "#fff",
        fontFamily: '"Quicksand Variable", "Quicksand", sans-serif',
        fontWeight: 600,
      },
    });
    lockTimerRef.current = window.setTimeout(
      disarmLock,
      LOCK_CONFIRM_WINDOW_MS,
    );
  }, [countdownStarted, disarmLock, t]);

  useEffect(() => {
    const load = async () => {
      try {
        const urlConfig = parseWindowConfig();

        const settings = await invoke<{
          durationSecs: number | null;
          reminderText: string | null;
        }>("get_reminder_settings");

        const duration =
          urlConfig.durationSecs ?? settings.durationSecs ?? 20;
        setReminderDuration(duration);
        setTimeLeft(duration);

        const text =
          urlConfig.reminderText ??
          settings.reminderText ??
          "";
        setReminderText(text);

        const [strict, style] = await Promise.all([
          urlConfig.isStrictMode ??
            invoke<boolean>("get_config_bool", {
              key: "usingStrictMode",
              defaultValue: false,
            }),
          // Previews don't pass a style in the URL; read the saved one.
          urlConfig.timerStyle ?? loadTimerStyle(),
        ]);
        setIsStrictMode(strict);
        setTimerStyle(isTimerStyle(style) ? style : "circle");

        setScreenTime({
          hours: urlConfig.screenTimeHours ?? 0,
          minutes: urlConfig.screenTimeMinutes ?? 0,
        });

        const updateAvailable =
          urlConfig.isUpdateAvailable ??
          (await invoke<boolean>("get_config_bool", {
            key: "isUpdateAvailable",
            defaultValue: false,
          }));

        if (updateAvailable) {
          toast.success(t("reminderOverlay.updateAvailable"), {
            duration: 2000,
            position: "bottom-right",
            icon: <CloudDownload />,
          });
        }

        const stats = await invoke<{
          canSnooze: boolean;
          snoozesSession: number;
          snoozesAllowedPerSession: number;
          snoozesToday: number;
          snoozesAllowedPerDay: number;
        }>("get_break_stats");
        setCanSnooze(stats.canSnooze);
        setSkipStats(stats);
      } catch (error) {
        console.error("[ReminderOverlay] failed to load settings:", error);
      } finally {
        setTimeout(() => setIsLoading(false), 500);
      }
    };

    load();
  }, []);

  useEffect(() => {
    if (!isLoading) {
      const timer = setTimeout(() => setCountdownStarted(true), 500);
      return () => clearTimeout(timer);
    }
  }, [isLoading]);

  const handlePlayAudio = async () => {
    try {
      const resourceDirDataPath = await path.resourceDir();
      const filePath = await path.join(resourceDirDataPath, "done.mp3");
      const reminderEndSound = new Audio(convertFileSrc(filePath));
      reminderEndSound.play();
    } catch (error) {
      console.error("Error playing audio:", error);
    }
  };

  useEffect(() => {
    if (!countdownStarted) return;

    if (timeLeft <= 1 && isPremium) {
      handlePlayAudio();
    }
    if (timeLeft <= 0) {
      handleBreakComplete();
      return;
    }

    const timer = setInterval(() => {
      setTimeLeft((prev) => prev - 1);
    }, 1000);

    return () => clearInterval(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [timeLeft, isPremium, countdownStarted]);

  const progressPercentage =
    reminderDuration > 0 ? (timeLeft / reminderDuration) * 100 : 0;
  const displayText =
    reminderText || t("reminderOverlay.defaultMessage");
  // The value one second ago, so changed digits can roll out.
  const lastSecond =
    countdownStarted && timeLeft < reminderDuration ? timeLeft + 1 : undefined;
  const paddedTime = String(timeLeft).padStart(2, "0");
  const paddedLastSecond =
    lastSecond === undefined ? undefined : String(lastSecond).padStart(2, "0");
  const clockTime = formatClock(timeLeft);
  const clockLastSecond =
    lastSecond === undefined ? undefined : formatClock(lastSecond);

  // Lock button beside Skip (see docs/lock-screen.md): clicking it runs
  // the two-step arm/confirm cycle that locks the OS screen. It is
  // always part of the skip row during a running break — even in Strict
  // Mode, where the skip button itself is hidden — because locking
  // respects the break instead of escaping it.
  const lockButton = (
    <button
      type="button"
      onClick={() => void activateLockScreen()}
      aria-label={t("reminderOverlay.lockScreen")}
      title={t("reminderOverlay.lockScreen")}
      className="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-white/20 bg-white/5 opacity-90 shadow-lg backdrop-blur-2xl transition-all hover:scale-105 hover:bg-white/10"
    >
      <Lock className="h-4 w-4" />
    </button>
  );

  const glassSkipButtonOnly = !isStrictMode && canSnooze && (
    <Button
      onClick={handleSnooze}
      variant="outline"
      className="countdown-font rounded-full border border-white/20 bg-white/5 px-5 text-sm opacity-90 shadow-lg backdrop-blur-2xl transition-all hover:scale-105 hover:bg-white/10"
    >
      <ChevronsRight className="mr-1 h-4 w-4" />
      {t("reminderOverlay.skipThisTime")}
    </Button>
  );

  const skipRow = (
    <div
      className="reminder-rise mt-[clamp(1.25rem,3vmin,2rem)] flex items-center gap-2"
      style={{ animationDelay: "420ms" }}
    >
      {glassSkipButtonOnly}
      {lockButton}
    </div>
  );

  // Every countdown size is derived from the live viewport, so the same
  // overlay fits a 1366x768 laptop, a scaled-down window, or a 4K display.
  // Seconds-based timers show `20` or `300`; clock timers always show `MM:SS`.
  const secondsGlyphs = paddedTime.length;
  const digitSize = {
    bar: barDigitSize(vw, vh, secondsGlyphs),
    circle: circleDigitSize(vw, vh, secondsGlyphs),
    dial: dialDigitSize(vw, vh),
    vertical: verticalDigitSize(vw, vh),
  };
  const messageFontSize = messageSize(vw, vh);
  const metaFontSize = metaSize(vw, vh);
  const splashFontSize = splashSize(vw, vh);
  // Ring diameter for the circle timer: sized to hug the digits (see
  // circleRingSize) so it lives inside the top section without crowding
  // the message and controls below.
  const ringSize = circleRingSize(vw, vh);

  // One shared meta row (current time • screen-on time) for every skin, so
  // type, spacing and separator treatment stay identical everywhere. The
  // vertical skin aligns it to the start of its side column.
  const finiteSkipsRemaining = [
    skipStats && skipStats.snoozesAllowedPerSession > 0
      ? skipStats.snoozesAllowedPerSession - skipStats.snoozesSession
      : null,
    skipStats && skipStats.snoozesAllowedPerDay > 0
      ? skipStats.snoozesAllowedPerDay - skipStats.snoozesToday
      : null,
  ].filter((v): v is number => v !== null);
  const skipsRemaining = finiteSkipsRemaining.length
    ? Math.max(0, Math.min(...finiteSkipsRemaining))
    : null;

  const metaRow = (
    align: "center" | "start" = "center",
    className = "",
    delay = "280ms",
  ) => (
    <div
      className={`reminder-rise countdown-font flex flex-col ${
        align === "center" ? "items-center" : "items-start"
      } ${className}`}
      style={{ fontSize: metaFontSize, fontWeight: 500, animationDelay: delay }}
    >
      {/* Discoverability for double-Escape, just above the time row:
          one quiet static line in three parts split by vertical
          separators — the Esc hint, skips used this session, and skips
          remaining — all in the same small type. Shown only while
          skipping is allowed (hidden in Strict Mode /
          snooze-exhausted, like the button). */}
      {countdownStarted && !isStrictMode && canSnooze && (
        <div
          className={`mb-[0.9em] flex flex-wrap items-center gap-x-[0.8em] gap-y-1 opacity-70 ${
            align === "center" ? "justify-center" : "justify-start"
          }`}
          style={{
            fontSize: "0.85em",
            fontWeight: 600,
            letterSpacing: "0.01em",
          }}
        >
          <span>{t("reminderOverlay.escapeHintShort")}</span>
          {skipStats && (
            <>
              <span
                aria-hidden="true"
                className="inline-block h-[1.05em] w-px shrink-0 bg-current opacity-30"
              />
              <span className="inline-flex items-center gap-[0.35em]">
                <FastForward
                  className="h-[1.05em] w-[1.05em] shrink-0"
                  aria-hidden="true"
                />
                {t("reminderOverlay.skipsEscaped", {
                  count: skipStats.snoozesSession,
                })}
              </span>
              <span
                aria-hidden="true"
                className="inline-block h-[1.05em] w-px shrink-0 bg-current opacity-30"
              />
              <span className="inline-flex items-center gap-[0.35em]">
                <Hourglass
                  className="h-[1em] w-[1em] shrink-0"
                  aria-hidden="true"
                />
                {skipsRemaining === null
                  ? t("reminderOverlay.skipsUnlimited")
                  : t("reminderOverlay.skipsLeft", {
                      count: skipsRemaining,
                    })}
              </span>
            </>
          )}
        </div>
      )}
      <div
        className={`flex flex-wrap items-center gap-x-[clamp(0.75rem,1.8vmin,1.25rem)] gap-y-1 opacity-55 ${
          align === "center" ? "justify-center" : "justify-start"
        }`}
      >
        <CurrentTime />
        <span className="h-[0.32em] w-[0.32em] shrink-0 rounded-full bg-black/40 dark:bg-white/40" />
        <ScreenOnTime timeCount={screenTime} />
      </div>
    </div>
  );

  const messageBlock = (
    <p
      className="reminder-rise w-[min(80vw,72rem)] text-center text-balance countdown-font leading-snug tracking-tight"
      style={{ fontSize: messageFontSize, animationDelay: "150ms" }}
    >
      {displayText}
    </p>
  );

  const renderTimer = () => {
    switch (timerStyle) {
      case "bar":
        // Reference cluster: digits with the "s" suffix, red progress bar
        // directly beneath, message, skip button, then the time row —
        // one tight centered group (gaps ≈5-6% of the short side), like
        // dial's composition rather than a spread across the screen.
        return (
          <div className="flex h-full w-full flex-col items-center justify-center px-4">
            <div className="reminder-pop flex flex-col items-center">
              <div
                className="flex items-end"
                style={{ fontSize: digitSize.bar }}
              >
                <CountdownNumerals
                  value={paddedTime}
                  previous={paddedLastSecond}
                />
                <span
                  className="ml-[0.08em] countdown-font opacity-70"
                  style={{ fontSize: "0.24em", marginBottom: "0.34em" }}
                >
                  s
                </span>
              </div>
              <div className="mt-[clamp(0.5rem,1.2vmin,1rem)] w-[min(26rem,55vw)]">
                <Progress
                  value={progressPercentage}
                  className="h-[clamp(0.75rem,1.6vmin,1.25rem)] bg-black/20 [&_[data-slot=progress-indicator]]:bg-[#FE4C55] dark:bg-white/15"
                />
              </div>
            </div>

            <div className="mt-[clamp(2rem,6vmin,4rem)]">{messageBlock}</div>
            <div
              className="reminder-rise mt-[clamp(1.75rem,5.5vmin,3.5rem)] flex items-center gap-2"
              style={{ animationDelay: "280ms" }}
            >
              {!isStrictMode && canSnooze && (
                <Button
                  onClick={handleSnooze}
                  className="countdown-font flex transform items-center rounded-full bg-[#FE4C55] px-5 text-sm transition-transform hover:scale-105 hover:bg-[#e9464e]"
                >
                  <span>{t("reminderOverlay.skipThisTime")}</span>
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    viewBox="0 0 24 24"
                    fill="currentColor"
                    className="h-4 w-4"
                  >
                    <path d="M5.055 7.06C3.805 6.347 2.25 7.25 2.25 8.69v8.122c0 1.44 1.555 2.343 2.805 1.628L12 14.471v2.34c0 1.44 1.555 2.343 2.805 1.628l7.108-4.061c1.26-.72 1.26-2.536 0-3.256l-7.108-4.061C13.555 6.346 12 7.249 12 8.689v2.34L5.055 7.061Z" />
                  </svg>
                </Button>
              )}
              {lockButton}
            </div>
            {metaRow("center", "mt-[clamp(1.5rem,5vmin,3.25rem)]", "420ms")}
          </div>
        );

      case "dial":
        // Reference placement (measured from the design screenshot): the
        // digits sit centered just above the middle (≈40% of the height,
        // ≈14% tall), the message follows immediately beneath them
        // (≈53%), then a long breath of empty space before the controls
        // anchored at the bottom — skip button above the time row, which
        // tucks in near the bottom edge. The fractions below reproduce
        // those proportions at any viewport size.
        return (
          <>
            <EdgeDialTimer
              timeLeft={timeLeft}
              duration={reminderDuration}
              running={countdownStarted}
            />
            <div className="grid h-full w-full grid-rows-[minmax(0,1.08fr)_auto_minmax(0,0.92fr)]">
              <div className="flex min-h-0 items-end justify-center">
                <CountdownNumerals
                  value={clockTime}
                  previous={clockLastSecond}
                  className="reminder-pop"
                  style={{ fontSize: digitSize.dial }}
                />
              </div>
              <div className="flex items-center justify-center px-4">
                {messageBlock}
              </div>
              <div className="flex min-h-0 flex-col items-center justify-end pb-[clamp(2.25rem,8vh,5rem)]">
                {skipRow}
                {metaRow("center", "mt-[clamp(0.75rem,2vh,1.25rem)]")}
              </div>
            </div>
          </>
        );

      case "vertical":
        // The vertical skin's defining triptych is digits | bar | message,
        // so its copy lives in the right-hand column (left-aligned) rather
        // than in the 80%-wide centered stack the other skins use. Spacing
        // and type steps match the shared system regardless.
        return (
          <div className="reminder-pop grid h-full w-full grid-cols-[1fr_auto_1fr] items-center gap-[clamp(2rem,6vmin,4.5rem)]">
            <div className="flex justify-end">
              <CountdownNumerals
                value={clockTime}
                previous={clockLastSecond}
                style={{ fontSize: digitSize.vertical }}
              />
            </div>
            <VerticalBarTimer
              timeLeft={timeLeft}
              duration={reminderDuration}
              running={countdownStarted}
            />
            <div className="flex max-w-[34vw] flex-col items-start">
              <p
                className="reminder-rise countdown-font text-balance leading-snug tracking-tight"
                style={{ fontSize: messageFontSize, animationDelay: "150ms" }}
              >
                {displayText}
              </p>
              {metaRow("start", "mt-[clamp(1.25rem,3vmin,2rem)]")}
              {skipRow}
            </div>
          </div>
        );

      default:
        // Reference placement for circle: ring, divider and message form
        // one side-by-side row in the upper section (ring ≈0.30 of the
        // short side, divider ≈55% of the ring's height, message
        // left-aligned beside it), with the skip button and time row
        // anchored at the bottom like dial.
        return (
          <div className="grid h-full w-full grid-rows-[minmax(0,1.05fr)_minmax(0,1fr)]">
            <div className="flex min-h-0 items-center justify-center px-4">
              <div className="reminder-pop flex items-center justify-center gap-[clamp(1.25rem,5vmin,3.5rem)]">
                <div
                  className="relative shrink-0"
                  style={{ height: ringSize, width: ringSize }}
                >
                  <svg className="h-full w-full -rotate-90" viewBox="0 0 110 110">
                    <circle
                      className="stroke-black/10 transition-colors dark:stroke-white/10"
                      strokeWidth="6"
                      fill="transparent"
                      r="50"
                      cx="55"
                      cy="55"
                    />
                    <circle
                      className="stroke-black transition-colors dark:stroke-white"
                      strokeWidth="6"
                      strokeDasharray={314.16}
                      strokeDashoffset={314.16 * ((100 - progressPercentage) / 100)}
                      strokeLinecap="round"
                      fill="transparent"
                      r="50"
                      cx="55"
                      cy="55"
                    />
                  </svg>
                  <div
                    className="absolute inset-0 flex flex-col items-center justify-center"
                    style={{ fontSize: digitSize.circle }}
                  >
                    <CountdownNumerals
                      value={paddedTime}
                      previous={paddedLastSecond}
                    />
                  </div>
                </div>
                <div
                  aria-hidden="true"
                  className="w-px shrink-0 bg-foreground/25"
                  style={{ height: ringSize * 0.55 }}
                />
                <p
                  className="reminder-rise w-[min(38vw,32rem)] text-balance countdown-font leading-snug tracking-tight"
                  style={{ fontSize: messageFontSize, animationDelay: "150ms" }}
                >
                  {displayText}
                </p>
              </div>
            </div>
            <div className="flex min-h-0 flex-col items-center justify-end pb-[clamp(2.25rem,8vh,5rem)]">
              {skipRow}
              {metaRow("center", "mt-[clamp(0.75rem,2vh,1.25rem)]")}
            </div>
          </div>
        );
    }
  };

  return (
    <div className="absolute inset-0 z-10">
      <div className="relative flex h-full w-full flex-col items-center justify-center px-4">
        {isLoading ? (
          <div
            className="countdown-font reminder-pop tracking-tight"
            style={{ fontSize: splashFontSize, fontWeight: 700 }}
          >
            Ready?
          </div>
        ) : (
          renderTimer()
        )}
      </div>

      {/* To-dos are free for everyone, including the break overlay. The local
          Suspense boundary keeps the lazy chunk from hiding the whole overlay
          while it loads (its suspension would otherwise bubble up to the
          DeferredReminderOverlay boundary). */}
      {!isLoading && (
        <Suspense fallback={null}>
          <TodayTodoTasks
            className={
              timerStyle === "dial" ? "bottom-[8vmin] right-[8vmin]" : undefined
            }
          />
        </Suspense>
      )}
      <Toaster />
    </div>
  );
};

export default ReminderOverlay;
