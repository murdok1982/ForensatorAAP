import { BrowserRouter, Routes, Route, Navigate } from "react-router-dom";
import { useAuthStore } from "./stores/authStore";
import { ToastProvider } from "./components/ui/Toast";
import MainLayout from "./components/layout/MainLayout";
import Login from "./pages/Login";
import Dashboard from "./pages/Dashboard";
import Cases from "./pages/Cases";
import CaseDetail from "./pages/CaseDetail";
import ModuleView from "./pages/ModuleView";
import USBDetection from "./pages/USBDetection";
import DiskImaging from "./components/forensic/DiskImaging";
import SleuthKitAnalysis from "./components/forensic/SleuthKitAnalysis";
import ExtractionTechniques from "./components/forensic/ExtractionTechniques";
import Reports from "./pages/Reports";
import Settings from "./pages/Settings";

function ProtectedRoute({ children }: { children: React.ReactNode }) {
  const isAuthenticated = useAuthStore((state) => state.isAuthenticated);
  if (!isAuthenticated) return <Navigate to="/login" replace />;
  return <>{children}</>;
}

export default function App() {
  return (
    <BrowserRouter>
      <ToastProvider>
        <Routes>
          <Route path="/login" element={<Login />} />
          <Route
            path="/"
            element={
              <ProtectedRoute>
                <MainLayout />
              </ProtectedRoute>
            }
          >
            <Route index element={<Dashboard />} />
            <Route path="cases" element={<Cases />} />
            <Route path="cases/:id" element={<CaseDetail />} />
            <Route path="module/:module" element={<ModuleView />} />
            <Route path="usb" element={<USBDetection />} />
            <Route path="disk-imaging" element={<DiskImaging />} />
            <Route path="sleuthkit" element={<SleuthKitAnalysis />} />
            <Route path="extraction-techniques" element={<ExtractionTechniques />} />
            <Route path="reports" element={<Reports />} />
            <Route path="settings" element={<Settings />} />
          </Route>
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </ToastProvider>
    </BrowserRouter>
  );
}
