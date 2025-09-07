# 🥬 KaleGuard Vault - Frontend Demo

A modern Next.js frontend demonstrating the complete **Vault + Reflector + Withdraw** flow with optional **Pension Hoard** and **Wager Market** extensions.

## 🚀 Quick Start

```bash
cd frontend
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) to see the demo.

## 🎯 Demo Flow

### **Core Flow: Vault + Reflector + Withdraw**
1. **Deposit KALE** → 100 KALE into KaleVault
2. **Live Oracle** → Reflector provides real-time KALE price updates
3. **Auto-harvest** → Vault calculates yield based on oracle data  
4. **Withdraw** → User gets KALE + 3% yield

### **Optional Extensions**
- **🏦 Pension Hoard**: Auto-routes yield to retirement fund during price spikes
- **🎲 Wager Market**: Stake small amounts on KALE price predictions

## 🎬 Features

✅ **Real-time Price Feed** - Simulates Reflector Oracle with 3-second updates  
✅ **Live Transaction States** - Loading spinners for deposit/withdraw operations  
✅ **Spike Detection** - Price movements ±5% trigger pension routing  
✅ **TWAP Analytics** - 5-min and 15-min time-weighted average prices  
✅ **Yield Calculations** - Preview expected returns before withdrawal  
✅ **Modern UI** - Clean, professional interface for demo presentations  

## 🏗️ Architecture

```
src/
├── components/
│   ├── VaultDashboard.tsx    # Main demo container
│   ├── VaultActions.tsx      # Deposit/Withdraw forms
│   ├── PriceFeed.tsx         # Oracle price display
│   ├── PensionHoard.tsx      # Retirement fund extension
│   └── WagerMarket.tsx       # Prediction market extension
└── app/
    └── page.tsx              # Entry point
```

## 🎪 Demo Tips

- Use **"Demo Deposit (100)"** and **"Demo Withdraw (50)"** buttons for quick flow
- Watch for **price spikes** to trigger pension routing
- **Wager Market** resolves in 30 seconds for quick demos
- **Progress indicators** show complete demo flow status

## 🔗 Integration Points

This frontend is designed to integrate with:
- **KaleVault Contract** (`depositKALE`, `withdrawShares`)
- **ReflectorClient Contract** (`getTWAP`, price spike detection)
- **Pension Contract** (auto-routing on spikes)
- **WagerMarket Contract** (price predictions)

---

**Perfect for showcasing the complete KaleGuard ecosystem in a 5-minute demo! 🚀**
