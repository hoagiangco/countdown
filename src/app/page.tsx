"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";

export default function HomePage() {
  const router = useRouter();

  useEffect(() => {
    router.replace("/control/");
  }, [router]);

  return (
    <main className="flex min-h-screen items-center justify-center bg-[#0f172a] text-slate-200">
      <p className="text-sm">Đang chuyển đến Bảng điều khiển...</p>
    </main>
  );
}
