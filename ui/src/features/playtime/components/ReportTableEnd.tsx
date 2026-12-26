import { useEffect, useRef } from 'react';

type ReportTableEndPropsType = {
  onReached: () => void;
};

const ReportTableEnd = ({
  onReached,
}: ReportTableEndPropsType) => {
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const end = endRef.current;

    if (!end) {
      return undefined;
    }

    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        onReached();
      }
    });

    observer.observe(end);

    return () => observer.disconnect();
  }, [
    onReached,
  ]);

  return <div aria-hidden="true" className="h-px" ref={endRef} />;
};

export default ReportTableEnd;
