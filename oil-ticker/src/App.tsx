import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

declare module "react" {
  interface HTMLAttributes<T> {
    "data-tauri-drag-region"?: boolean;
  }
}

interface PriceRow {
  name: string;
  price: string;
  pct: number;
}

interface PriceData {
  rows: PriceRow[];
}

const REFRESH_INTERVAL = 15 * 60 * 1000;

function rowColor(pct: number): string {
  if (pct > 0.05) return "#ff4444";
  if (pct < -0.05) return "#00ff41";
  return "#ffb000";
}

export default function App() {
  const [data, setData] = useState<PriceData | null>(null);
  const [updated, setUpdated] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(false);

  const fetchPrices = async () => {
    try {
      const result = await invoke<PriceData>("fetch_prices");
      setData(result);
      setError(false);
      setUpdated(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
    } catch (e) {
      console.error("fetch_prices failed", e);
      setError(true);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchPrices();
    const iv = setInterval(fetchPrices, REFRESH_INTERVAL);
    return () => clearInterval(iv);
  }, []);

  const handleMouseDown = async (e: React.MouseEvent) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("button")) return;
    await getCurrentWindow().startDragging();
  };

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    fetchPrices();
  };

  return (
    <div className="crt" onMouseDown={handleMouseDown} onContextMenu={handleContextMenu}>
      <div className="scanlines" />
      <button className="quit-btn" onClick={() => getCurrentWindow().close()}>✕</button>

      <div className="board">
        {loading && <div className="info-row">Fetching...</div>}
        {error   && <div className="info-row err">Error — right-click to retry</div>}

        {data?.rows.map(row => (
          <div key={row.name} className="price-row" style={{ color: rowColor(row.pct) }}>
            <span className="col-name">{row.name}</span>
            <span className="col-price">
              {row.pct > 0.05 ? "↑ " : row.pct < -0.05 ? "↓ " : "  "}
              {row.price}
            </span>
          </div>
        ))}

        {updated && <div className="status-row">↻ {updated}</div>}
      </div>
    </div>
  );
}
