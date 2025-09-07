import Image from "next/image";
import { VaultDashboard } from "../components/VaultDashboard";

export default function Home() {
  return (
    <div className="min-h-screen bg-gradient-to-br from-green-50 to-blue-50 flex items-center justify-center">
      <VaultDashboard />
    </div>
  );
}
