import type { LucideIcon } from "lucide-react";

interface Props {
  icon: LucideIcon;
  title: string;
  body: React.ReactNode;
  action?: React.ReactNode;
}

export default function Empty({ icon: Icon, title, body, action }: Props) {
  return (
    <div className="flex h-full flex-col items-center justify-center px-6 text-center">
      <div className="mb-4 grid size-11 place-items-center rounded-pop bg-raised text-text-3 shadow-[inset_0_0_0_1px_var(--line-1)]">
        <Icon size={20} strokeWidth={1.75} />
      </div>
      <h2 className="text-md font-[650] text-text-1">{title}</h2>
      <p className="mt-1 max-w-[44ch] text-sm text-text-2">{body}</p>
      {action && <div className="mt-4">{action}</div>}
    </div>
  );
}
