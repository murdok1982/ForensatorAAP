import { create } from "zustand";
import type { BootstrapRequest, User } from "@/lib/types";
import { api } from "@/lib/api";
import { setToken, getToken, clearToken } from "@/lib/tokenManager";

interface AuthState {
  user: User | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
  login: (username: string, password: string) => Promise<void>;
  bootstrap: (request: BootstrapRequest) => Promise<void>;
  logout: () => Promise<void>;
  checkAuth: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set) => ({
  user: null,
  isAuthenticated: false,
  isLoading: true,
  error: null,

  login: async (username, password) => {
    set({ isLoading: true, error: null });
    try {
      const response = await api.auth.login(username, password);
      setToken(response.token);
      set({ user: response.user, isAuthenticated: true, isLoading: false });
    } catch (err) {
      set({ error: String(err), isLoading: false });
      throw err;
    }
  },

  bootstrap: async (request) => {
    set({ isLoading: true, error: null });
    try {
      const response = await api.auth.bootstrapAdministrator(request);
      setToken(response.token);
      set({ user: response.user, isAuthenticated: true, isLoading: false });
    } catch (err) {
      set({ error: String(err), isLoading: false });
      throw err;
    }
  },

  logout: async () => {
    const token = getToken() || "";
    try {
      await api.auth.logout(token);
    } finally {
      clearToken();
      set({ user: null, isAuthenticated: false });
    }
  },

  checkAuth: async () => {
    try {
      const token = getToken();
      if (!token) {
        set({ user: null, isAuthenticated: false, isLoading: false });
        return;
      }
      const user = await api.auth.getCurrentUser(token);
      set({ user, isAuthenticated: true, isLoading: false });
    } catch {
      clearToken();
      set({ user: null, isAuthenticated: false, isLoading: false });
    }
  },
}));
