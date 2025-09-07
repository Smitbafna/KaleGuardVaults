'use client';

import { useState, useEffect } from 'react';
import { VaultActions } from './VaultActions';
import { PriceFeed } from './PriceFeed';
import { PensionHoard } from './PensionHoard';
import { WagerMarket } from './WagerMarket';

interface VaultState {
  kaleBalance: number;
  vaultShares: number;
  totalYield: number;
  pensionBalance: number;
}

export function VaultDashboard() {
  const [vaultState, setVaultState] = useState<VaultState>({
    kaleBalance: 1000, 
    vaultShares: 0,
    totalYield: 0,
    pensionBalance: 0,
  });

  const [kalePrice, setKalePrice] = useState(0.01);
  const [activeExtension, setActiveExtension] = useState<'pension' | 'wager' | null>(null);
  const [isLoading, setIsLoading] = useState(false);

  
  useEffect(() => {
    const interval = setInterval(() => {
      const variation = (Math.random() - 0.5) * 0.002;
      setKalePrice(prev => Math.max(0.005, prev + variation));
    }, 3000);

    return () => clearInterval(interval);
  }, []);

  const handleDeposit = async (amount: number) => {
    setIsLoading(true);
    
   
    await new Promise(resolve => setTimeout(resolve, 1500));
    
    setVaultState(prev => ({
      ...prev,
      kaleBalance: prev.kaleBalance - amount,
      vaultShares: prev.vaultShares + amount,
    }));
    
    setIsLoading(false);
  };

  const handleWithdraw = async (shares: number) => {
    setIsLoading(true);
    
  
    await new Promise(resolve => setTimeout(resolve, 1500));
    
    const yieldAmount = shares * 0.03; 
    const totalWithdraw = shares + yieldAmount;
    
    setVaultState(prev => ({
      ...prev,
      vaultShares: prev.vaultShares - shares,
      kaleBalance: prev.kaleBalance + totalWithdraw,
      totalYield: prev.totalYield + yieldAmount,
    }));
    
    setIsLoading(false);
  };

  const handlePensionRoute = (amount: number) => {
    setVaultState(prev => ({
      ...prev,
      pensionBalance: prev.pensionBalance + amount,
    }));
  };

  return (
    <div className="min-h-screen bg-gradient-to-br from-emerald-50 to-teal-100 p-6">
      <div className="max-w-6xl mx-auto space-y-8">
        
       
        <div className="text-center space-y-4">
          <h1 className="text-4xl font-bold text-emerald-900">
             KaleGuard Vault Demo
          </h1>
          <p className="text-lg text-emerald-700 max-w-2xl mx-auto">
            Experience the complete flow: Deposit → Oracle Price Feed → Harvest → Withdraw
          </p>
        </div>

       
        <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
          <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
            <h3 className="text-sm font-medium text-emerald-600">KALE Balance</h3>
            <p className="text-2xl font-bold text-emerald-900">{vaultState.kaleBalance.toFixed(2)}</p>
          </div>
          
          <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
            <h3 className="text-sm font-medium text-emerald-600">Vault Shares</h3>
            <p className="text-2xl font-bold text-emerald-900">{vaultState.vaultShares.toFixed(2)}</p>
          </div>
          
          <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
            <h3 className="text-sm font-medium text-emerald-600">Total Yield Earned</h3>
            <p className="text-2xl font-bold text-emerald-900">{vaultState.totalYield.toFixed(3)}</p>
          </div>
          
          <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
            <h3 className="text-sm font-medium text-emerald-600">USD Value</h3>
            <p className="text-2xl font-bold text-emerald-900">
              ${(vaultState.vaultShares * kalePrice).toFixed(4)}
            </p>
          </div>
        </div>

     
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
          
         
          <div className="space-y-6">
            <VaultActions
              vaultState={vaultState}
              onDeposit={handleDeposit}
              onWithdraw={handleWithdraw}
              isLoading={isLoading}
            />
          </div>

          {/* Right Column: Price Feed */}
          <div className="space-y-6">
            <PriceFeed 
              kalePrice={kalePrice}
              onPriceSpike={handlePensionRoute}
            />
          </div>
        </div>

      
        <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
          <h3 className="text-lg font-semibold text-emerald-900 mb-4">
             Optional Extensions
          </h3>
          
          <div className="flex gap-4 mb-6">
            <button
              onClick={() => setActiveExtension(activeExtension === 'pension' ? null : 'pension')}
              className={`px-4 py-2 rounded-lg transition-colors ${
                activeExtension === 'pension'
                  ? 'bg-emerald-600 text-white'
                  : 'bg-emerald-100 text-emerald-700 hover:bg-emerald-200'
              }`}
            >
              Pension Hoard
            </button>
            
            <button
              onClick={() => setActiveExtension(activeExtension === 'wager' ? null : 'wager')}
              className={`px-4 py-2 rounded-lg transition-colors ${
                activeExtension === 'wager'
                  ? 'bg-emerald-600 text-white'
                  : 'bg-emerald-100 text-emerald-700 hover:bg-emerald-200'
              }`}
            >
               Wager Market
            </button>
          </div>

          {activeExtension === 'pension' && (
            <PensionHoard 
              pensionBalance={vaultState.pensionBalance}
              kalePrice={kalePrice}
            />
          )}

          {activeExtension === 'wager' && (
            <WagerMarket 
              kalePrice={kalePrice}
              currentBalance={vaultState.kaleBalance}
            />
          )}
        </div>

        
        <div className="bg-emerald-600 text-white rounded-xl p-6">
          <h3 className="text-lg font-semibold mb-3"> Demo Flow Progress</h3>
          <div className="space-y-2">
            <div className="flex items-center gap-3">
              <span className={`w-3 h-3 rounded-full ${vaultState.vaultShares > 0 ? 'bg-green-400' : 'bg-emerald-400'}`} />
              <span>1. Deposit KALE into Vault</span>
            </div>
            <div className="flex items-center gap-3">
              <span className="w-3 h-3 rounded-full bg-green-400" />
              <span>2. Reflector Oracle provides live KALE price</span>
            </div>
            <div className="flex items-center gap-3">
              <span className={`w-3 h-3 rounded-full ${vaultState.totalYield > 0 ? 'bg-green-400' : 'bg-emerald-400'}`} />
              <span>3. Harvest yield and withdraw with profits</span>
            </div>
            <div className="flex items-center gap-3">
              <span className={`w-3 h-3 rounded-full ${activeExtension ? 'bg-green-400' : 'bg-emerald-400'}`} />
              <span>4. Optional: Pension routing or Wager market</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
