let sessionToken: string | null = null;

export function setToken(token: string | null): void {
  sessionToken = token;
}

export function getToken(): string | null {
  return sessionToken;
}

export function clearToken(): void {
  sessionToken = null;
}
