import { useEffect, useCallback } from 'react';

type KeyHandler = (event: KeyboardEvent) => void;

interface KeyBindings {
  [key: string]: KeyHandler;
}

export function useKeyboard(bindings: KeyBindings, enabled: boolean = true) {
  const handleKeyDown = useCallback(
    (event: KeyboardEvent) => {
      if (!enabled) return;

      // Don't trigger if user is typing in an input
      if (
        event.target instanceof HTMLInputElement ||
        event.target instanceof HTMLTextAreaElement ||
        (event.target as HTMLElement)?.isContentEditable
      ) {
        return;
      }

      const key = event.key.toLowerCase();
      const handler = bindings[key] || bindings[event.code];

      if (handler) {
        event.preventDefault();
        handler(event);
      }
    },
    [bindings, enabled]
  );

  useEffect(() => {
    if (enabled) {
      window.addEventListener('keydown', handleKeyDown);
      return () => window.removeEventListener('keydown', handleKeyDown);
    }
  }, [handleKeyDown, enabled]);
}

export function useCurationKeyboard(
  onApprove: () => void,
  onReject: () => void,
  onZoom: () => void,
  onBack: () => void,
  enabled: boolean = true
) {
  useKeyboard(
    {
      arrowright: onApprove,
      arrowleft: onReject,
      ' ': onZoom, // Space
      escape: onBack,
      backspace: onBack,
    },
    enabled
  );
}
