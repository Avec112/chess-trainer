/** Every text the player sees, except opening content. Translate the app here. */
export const text = {
  start: "Starting position",
  startHint: "Step forward to see the first move.",
  back: "Back",
  forward: "Forward",
  loadFailed: "The opening could not be loaded.",
  board: (side: "white" | "black") => `Chess board seen from ${side === "white" ? "White" : "Black"}'s side`,
  piece: (piece: string, square: string) => {
    const color = piece[0] === "w" ? "White" : "Black";
    const kinds: Record<string, string> = {
      K: "king",
      Q: "queen",
      R: "rook",
      B: "bishop",
      N: "knight",
      P: "pawn",
    };
    return `${color} ${kinds[piece[1]]} on ${square}`;
  },
};
