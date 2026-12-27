import React, { lazy, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { getCurrentWebviewWindow, WebviewWindow } from "@tauri-apps/api/webviewWindow";
import toast, { Toaster } from "react-hot-toast";
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import * as path from "@tauri-apps/api/path";
import { Progress } from "../ui/progress";
import CurrentTime from "../CurrentTime";
import ScreenOnTime from "../ScreenOnTime";
import { Button } from "../ui/button";
import { ChevronsRight, CloudDownload } from "lucide-react";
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

        const stats = await invoke<{ canSnooze: boolean }>("get_break_stats");
        setCanSnooze(stats.canSnooze);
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

  const glassSkipButton = !isStrictMode && canSnooze && (
    <Button
      onClick={handleSnooze}
      variant="outline"
      style={{ animationDelay: "420ms" }}
      className="countdown-font reminder-rise mt-[clamp(1.25rem,3vmin,2rem)] rounded-full border border-white/20 bg-white/5 px-5 text-sm opacity-90 shadow-lg backdrop-blur-2xl transition-all hover:scale-105 hover:bg-white/10"
    >
      <ChevronsRight className="mr-1 h-4 w-4" />
      {t("reminderOverlay.skipThisTime")}
    </Button>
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
  const metaRow = (align: "center" | "start" = "center", className = "") => (
    <div
      className={`reminder-rise flex flex-wrap items-center gap-x-[clamp(0.75rem,1.8vmin,1.25rem)] gap-y-1 countdown-font opacity-55 ${
        align === "center" ? "justify-center" : "justify-start"
      } ${className}`}
      style={{ fontSize: metaFontSize, fontWeight: 500, animationDelay: "280ms" }}
    >
      <CurrentTime />
      <span className="h-[0.32em] w-[0.32em] shrink-0 rounded-full bg-black/40 dark:bg-white/40" />
      <ScreenOnTime timeCount={screenTime} />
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

  const controlsBlock = (skipButton: React.ReactNode) => (
    <div className="flex flex-col items-center">
      {metaRow("center")}
      {skipButton}
    </div>
  );

  // Bar uses a three-section composition — timer (top), message
  // (middle), controls (bottom) — so it keeps the same calm, uncrowded
  // layout from a 1366x768 laptop up to the largest displays: the timer
  // centers in its own zone instead of competing with the text, and
  // zones shrink/grow with the viewport. (Dial and circle have their own
  // reference-based placements below; vertical is a side triptych.)
  const threeSection = (timer: React.ReactNode, controls: React.ReactNode) => (
    <div className="grid h-full w-full grid-rows-[minmax(0,1.15fr)_auto_minmax(0,0.65fr)]">
      <div className="flex min-h-0 items-center justify-center">{timer}</div>
      <div className="flex items-center justify-center px-4">{messageBlock}</div>
      <div className="flex min-h-0 flex-col items-center justify-center">
        {controls}
      </div>
    </div>
  );

  const renderTimer = () => {
    switch (timerStyle) {
      case "bar":
        return threeSection(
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
            <div className="mt-[clamp(0.75rem,2vmin,1.25rem)] w-[min(20rem,50vw)]">
              <Progress value={progressPercentage} />
            </div>
          </div>,
          controlsBlock(
            !isStrictMode &&
              canSnooze && (
                <div
                  className="reminder-rise mt-[clamp(1.25rem,3vmin,2rem)]"
                  style={{ animationDelay: "420ms" }}
                >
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
                </div>
              ),
          ),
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
                {glassSkipButton}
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
              {glassSkipButton}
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
              {glassSkipButton}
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
            style={{ fontSize: splashFontSize }}
          >
            Ready?
          </div>
        ) : (
          renderTimer()
        )}
      </div>

      {/* To-dos are free for everyone, including the break overlay. */}
      {!isLoading && (
        <TodayTodoTasks
          className={
            timerStyle === "dial" ? "bottom-[8vmin] right-[8vmin]" : undefined
          }
        />
      )}
      <Toaster />
    </div>
  );
};

export default ReminderOverlay;
