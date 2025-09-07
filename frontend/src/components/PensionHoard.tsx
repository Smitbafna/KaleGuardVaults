'use client';

import { useEffect, useState } from 'react';
import { Client as PensionHoardClient, networks as pensionNetworks } from '../../packages/pension_hoard/src';

interface PensionHoardProps {
  farmer: string; 
  kalePrice: number;
}

export function PensionHoard({ farmer, kalePrice }: PensionHoardProps) {
  const [pensionBalance, setPensionBalance] = useState<number>(0);
  const [loading, setLoading] = useState<boolean>(true);

  useEffect(() => {
    async function fetchPensionBalance() {
      setLoading(true);
      try {
        const client = new PensionHoardClient({
          contractId: pensionNetworks.testnet.contractId,
          networkPassphrase: pensionNetworks.testnet.networkPassphrase,
        });
        const tx = await client.get_pension_balance({ farmer });
        setPensionBalance(Number(tx.result));
      } catch (err) {
        setPensionBalance(0);
      }
      setLoading(false);
    }
    fetchPensionBalance();
  }, [farmer]);

  const usdValue = pensionBalance * kalePrice;
  const projectedBalance = pensionBalance * 1.12; 
  const projectedUsd = projectedBalance * kalePrice;

  return (
    <div className="bg-gradient-to-br from-blue-50 to-indigo-100 rounded-lg p-6 border border-blue-200">
      <h4 className="text-lg font-semibold text-blue-900 mb-4 flex items-center gap-2">
         Pension Hoard
      </h4>
      
      <div className="space-y-4">
      
        <div className="bg-white rounded-lg p-4">
          {loading ? (
            <div className="text-blue-600">Loading pension balance...</div>
          ) : (
            <div className="grid grid-cols-2 gap-4">
              <div>
                <p className="text-sm text-blue-600">Retirement Reserve</p>
                <p className="text-xl font-bold text-blue-900">{pensionBalance.toFixed(2)} KALE</p>
                <p className="text-xs text-blue-500">${usdValue.toFixed(4)} USD</p>
              </div>
              
              <div>
                <p className="text-sm text-blue-600">Projected (1 Year)</p>
                <p className="text-xl font-bold text-blue-900">{projectedBalance.toFixed(2)} KALE</p>
                <p className="text-xs text-blue-500">${projectedUsd.toFixed(4)} USD</p>
              </div>
            </div>
          )}
        </div>

        
        <div className="bg-blue-50 border border-blue-200 rounded-lg p-3">
          <h5 className="font-medium text-blue-900 mb-2">📍 Auto-Routing Active</h5>
          <p className="text-sm text-blue-700">
            When KALE price spikes ±5%, vault automatically routes yield to your pension reserve.
          </p>
          <div className="mt-2 text-xs text-blue-600">
            • Spike Detection: Via Reflector Oracle
            • Auto-Route Amount: 2.5 KALE per spike
            • Target APY: 12% compounded
          </div>
        </div>

      
        <div className="bg-white rounded-lg p-4">
          <h5 className="font-medium text-blue-900 mb-3"> Retirement Milestones</h5>
          <div className="space-y-2">
            <div className="flex justify-between items-center">
              <span className="text-sm text-blue-600">Emergency Fund (1K KALE)</span>
              <div className="flex items-center gap-2">
                <div className="w-20 bg-blue-200 rounded-full h-2">
                  <div 
                    className="bg-blue-600 h-2 rounded-full transition-all"
                    style={{ width: `${Math.min(100, (pensionBalance / 1000) * 100)}%` }}
                  />
                </div>
                <span className="text-xs text-blue-500">{Math.min(100, Math.round((pensionBalance / 1000) * 100))}%</span>
              </div>
            </div>
            
            <div className="flex justify-between items-center">
              <span className="text-sm text-blue-600">Comfort Fund (5K KALE)</span>
              <div className="flex items-center gap-2">
                <div className="w-20 bg-blue-200 rounded-full h-2">
                  <div 
                    className="bg-blue-600 h-2 rounded-full transition-all"
                    style={{ width: `${Math.min(100, (pensionBalance / 5000) * 100)}%` }}
                  />
                </div>
                <span className="text-xs text-blue-500">{Math.min(100, Math.round((pensionBalance / 5000) * 100))}%</span>
              </div>
            </div>
          </div>
        </div>

     
        <div className="bg-blue-600 text-white rounded-lg p-3">
          <p className="text-sm font-medium mb-2"> Demo Feature</p>
          <p className="text-xs">
            Price spikes automatically trigger pension routing. Watch the balance grow as KALE price fluctuates!
          </p>
        </div>
      </div>
    </div>
  );
}
