import { useTranslation } from "react-i18next";
import { Monitor } from "lucide-react";

interface TimeCount {
  hours: number;
  minutes: number;
}

interface TimeDisplayProps {
  timeCount: TimeCount;
}

const ScreenOnTime: React.FC<TimeDisplayProps> = ({ timeCount }) => {
  const { t } = useTranslation();
  const { hours, minutes } = timeCount;
  return (
    <div>
      <Monitor className="mr-[0.4em] inline-block h-[1em] w-[1em] align-[-0.14em]" />
      <span className="">
        {t("common.screenOnTime", { hours, minutes })}
      </span>
    </div>
  );
};

export default ScreenOnTime;
