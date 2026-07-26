import SwapPool from "@/components/SwapPool";

export default function Home() {
  return (
    <div className="flex flex-col min-h-screen bg-zinc-950">
      <main className="flex-1 flex items-center justify-center px-4 py-12">
        <SwapPool />
      </main>
    </div>
  );
}
