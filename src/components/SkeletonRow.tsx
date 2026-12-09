export default function SkeletonRow({ fade }: { fade: number }) {
  return (
    <div aria-hidden className="row flex gap-3 px-4 py-3" style={{ opacity: fade }}>
      <div className="skeleton size-9 shrink-0 rounded-control" />
      <div className="flex-1 pt-0.5">
        <div className="skeleton h-3 w-2/5" />
        <div className="mt-3 flex gap-1.5">
          <div className="skeleton h-[26px] w-12" />
          <div className="skeleton h-[26px] w-12" />
          <div className="skeleton h-[26px] w-12" />
        </div>
      </div>
    </div>
  );
}
