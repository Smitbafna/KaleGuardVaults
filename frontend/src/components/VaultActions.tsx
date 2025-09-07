'use client';

import { useState } from 'react';

interface VaultState {
  kaleBalance: number;
  vaultShares: number;
  totalYield: number;
  pensionBalance: number;
}

interface VaultActionsProps {
  vaultState: VaultState;
  onDeposit: (amount: number) => Promise<void>;
  onWithdraw: (shares: number) => Promise<void>;
  isLoading: boolean;
}

export function VaultActions({ vaultState, onDeposit, onWithdraw, isLoading }: VaultActionsProps) {
  const [depositAmount, setDepositAmount] = useState('');
  const [withdrawAmount, setWithdrawAmount] = useState('');

  const handleDeposit = async () => {
    const amount = parseFloat(depositAmount);
    if (amount > 0 && amount <= vaultState.kaleBalance) {
      await onDeposit(amount);
      setDepositAmount('');
    }
  };

  const handleWithdraw = async () => {
    const amount = parseFloat(withdrawAmount);
    if (amount > 0 && amount <= vaultState.vaultShares) {
      await onWithdraw(amount);
      setWithdrawAmount('');
    }
  };

  return (
    <div className="space-y-6">
      
      {/* Deposit Section */}
      <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
        <h3 className="text-lg font-semibold text-emerald-900 mb-4 flex items-center gap-2">
          💰 Deposit KALE
        </h3>
        
        <div className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-emerald-700 mb-2">
              Amount to Deposit
            </label>
            <input
              type="number"
              value={depositAmount}
              onChange={(e) => setDepositAmount(e.target.value)}
              placeholder="Enter KALE amount"
              className="w-full px-4 py-3 border border-emerald-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-emerald-500"
              max={vaultState.kaleBalance}
            />
            <p className="text-xs text-emerald-600 mt-1">
              Available: {vaultState.kaleBalance.toFixed(2)} KALE
            </p>
          </div>
          
          <div className="flex gap-2">
            <button
              onClick={() => setDepositAmount((vaultState.kaleBalance * 0.25).toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              25%
            </button>
            <button
              onClick={() => setDepositAmount((vaultState.kaleBalance * 0.5).toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              50%
            </button>
            <button
              onClick={() => setDepositAmount((vaultState.kaleBalance * 0.75).toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              75%
            </button>
            <button
              onClick={() => setDepositAmount(vaultState.kaleBalance.toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              MAX
            </button>
          </div>

          <button
            onClick={handleDeposit}
            disabled={isLoading || !depositAmount || parseFloat(depositAmount) <= 0}
            className="w-full bg-emerald-600 text-white py-3 rounded-lg font-semibold hover:bg-emerald-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            {isLoading ? (
              <span className="flex items-center justify-center gap-2">
                <div className="w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />
                Processing...
              </span>
            ) : (
              'Deposit to Vault'
            )}
          </button>
        </div>
      </div>

      {/* Withdraw Section */}
      <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
        <h3 className="text-lg font-semibold text-emerald-900 mb-4 flex items-center gap-2">
          🏦 Withdraw Shares
        </h3>
        
        <div className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-emerald-700 mb-2">
              Shares to Withdraw
            </label>
            <input
              type="number"
              value={withdrawAmount}
              onChange={(e) => setWithdrawAmount(e.target.value)}
              placeholder="Enter share amount"
              className="w-full px-4 py-3 border border-emerald-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-emerald-500"
              max={vaultState.vaultShares}
            />
            <p className="text-xs text-emerald-600 mt-1">
              Available Shares: {vaultState.vaultShares.toFixed(2)}
            </p>
          </div>

          {/* Yield Preview */}
          {withdrawAmount && parseFloat(withdrawAmount) > 0 && (
            <div className="bg-emerald-50 border border-emerald-200 rounded-lg p-3">
              <p className="text-sm text-emerald-700">
                <strong>Expected Withdrawal:</strong>
              </p>
              <p className="text-lg font-semibold text-emerald-900">
                {(parseFloat(withdrawAmount) * 1.03).toFixed(3)} KALE
              </p>
              <p className="text-xs text-emerald-600">
                (Includes ~3% yield from auto-harvest)
              </p>
            </div>
          )}
          
          <div className="flex gap-2">
            <button
              onClick={() => setWithdrawAmount((vaultState.vaultShares * 0.25).toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              25%
            </button>
            <button
              onClick={() => setWithdrawAmount((vaultState.vaultShares * 0.5).toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              50%
            </button>
            <button
              onClick={() => setWithdrawAmount((vaultState.vaultShares * 0.75).toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              75%
            </button>
            <button
              onClick={() => setWithdrawAmount(vaultState.vaultShares.toString())}
              className="px-3 py-1 text-xs bg-emerald-100 text-emerald-700 rounded hover:bg-emerald-200"
            >
              ALL
            </button>
          </div>

          <button
            onClick={handleWithdraw}
            disabled={isLoading || !withdrawAmount || parseFloat(withdrawAmount) <= 0 || vaultState.vaultShares === 0}
            className="w-full bg-teal-600 text-white py-3 rounded-lg font-semibold hover:bg-teal-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            {isLoading ? (
              <span className="flex items-center justify-center gap-2">
                <div className="w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />
                Harvesting...
              </span>
            ) : (
              'Harvest & Withdraw'
            )}
          </button>
        </div>
      </div>

    
      <div className="bg-gradient-to-r from-emerald-600 to-teal-600 text-white rounded-xl p-4">
        <h4 className="font-semibold mb-3">🎬 Quick Demo Actions</h4>
        <div className="grid grid-cols-2 gap-2">
          <button
            onClick={() => {
              setDepositAmount('100');
              setTimeout(() => handleDeposit(), 100);
            }}
            disabled={isLoading}
            className="bg-white/20 hover:bg-white/30 py-2 px-3 rounded text-sm transition-colors"
          >
            Demo Deposit (100)
          </button>
          <button
            onClick={() => {
              if (vaultState.vaultShares >= 50) {
                setWithdrawAmount('50');
                setTimeout(() => handleWithdraw(), 100);
              }
            }}
            disabled={isLoading || vaultState.vaultShares < 50}
            className="bg-white/20 hover:bg-white/30 py-2 px-3 rounded text-sm transition-colors disabled:opacity-50"
          >
            Demo Withdraw (50)
          </button>
        </div>
      </div>
    </div>
  );
}
