import { Outlet } from "react-router-dom";
import Sidebar from "./Sidebar";
import Header from "./Header";

export default function MainLayout() {
  return (
    <div className="flex h-screen overflow-hidden bg-base">
      <Sidebar />
      <div className="flex-1 flex flex-col overflow-hidden">
        <a
          href="#main-content"
          className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-64 focus:z-50 focus:bg-primary focus:text-base focus:px-4 focus:py-2 focus:rounded-lg focus:text-body focus:font-medium"
        >
          Saltar al contenido principal
        </a>
        <Header />
        <main id="main-content" className="flex-1 overflow-y-auto p-8" tabIndex={-1}>
          <Outlet />
        </main>
      </div>
    </div>
  );
}
