import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Countdown Presenter",
  description: "Đồng hồ đếm giờ nổi toàn cục cho sự kiện",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="vi">
      <body className="antialiased selection:bg-sky-500/30">{children}</body>
    </html>
  );
}
