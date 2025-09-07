'use client';

import { useState, useEffect } from 'react';
import { Client as ReflectorClient, networks as reflectorNetworks } from '../../packages/reflector_client/src';

interface PriceFeedProps {
  tokenSymbol: string;
  onPriceSpike: (amount: number) => void;
}

export function PriceFeed({ tokenSymbol, onPriceSpike }: PriceFeedProps) {
  const [kalePrice, setKalePrice] = useState<number>(0);
  const [priceHistory, setPriceHistory] = useState<number[]>([]);
  const [lastPrice, setLastPrice] = useState<number>(0);
  const [isSpike, setIsSpike] = useState(false);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    async function fetchPrice() {
      setLoading(true);
      try {
        const client = new ReflectorClient({
          contractId: reflectorNetworks.testnet.contractId,
          networkPassphrase: reflectorNetworks.testnet.networkPassphrase,
        });
        const tx = await client.get_price({ token: tokenSymbol });
       
        const price = tx.result !== undefined && tx.result !== null ? Number(tx.result) : 0;
        setKalePrice(price);
      
        const priceChange = lastPrice ? ((price - lastPrice) / lastPrice) * 100 : 0;
        if (Math.abs(priceChange) > 5) {
          setIsSpike(true);
          onPriceSpike(2.5);
          setTimeout(() => setIsSpike(false), 2000);
        }
        setLastPrice(price);
        setPriceHistory(prev => {
          const newHistory = [...prev, price];
          return newHistory.slice(-20);
        });
      } catch (err) {
        setKalePrice(0);
      }
      setLoading(false);
    }
    fetchPrice();
    const interval = setInterval(fetchPrice, 3000);
    return () => clearInterval(interval);
  }, [tokenSymbol, lastPrice, onPriceSpike]);

  const priceChange = ((kalePrice - (priceHistory[priceHistory.length - 2] || kalePrice)) / (priceHistory[priceHistory.length - 2] || kalePrice)) * 100;

  return (
    <div className="space-y-6">
      
   
      <div className={`bg-white rounded-xl p-6 shadow-lg border-2 transition-all duration-300 ${
        isSpike ? 'border-orange-400 bg-orange-50' : 'border-emerald-200'
      }`}>
        <h3 className="text-lg font-semibold text-emerald-900 mb-4 flex items-center gap-2">
           Reflector Oracle Feed
        </h3>
        
        <div className="space-y-4">
          <div className="text-center">
            <p className="text-sm text-emerald-600 mb-2">KALE/USD Live Price</p>
            <p className={`text-4xl font-bold transition-colors ${
              isSpike ? 'text-orange-600' : 'text-emerald-900'
            }`}>
              ${kalePrice.toFixed(4)}
            </p>
            
            <div className="flex items-center justify-center gap-2 mt-2">
              <span className={`text-sm font-medium ${
                priceChange >= 0 ? 'text-green-600' : 'text-red-600'
              }`}>
                {priceChange >= 0 ? '↗' : '↘'} {Math.abs(priceChange).toFixed(2)}%
              </span>
              
              {isSpike && (
                <span className="bg-orange-100 text-orange-700 px-2 py-1 rounded-full text-xs font-medium animate-pulse">
                  SPIKE DETECTED!
                </span>
              )}
            </div>
          </div>

      
          <div className="bg-emerald-50 rounded-lg p-4">
            <p className="text-xs text-emerald-600 mb-2">Price Trend (Last 20 Updates)</p>
            <div className="flex items-end gap-1 h-16">
              {priceHistory.map((price, index) => {
                const height = ((price - 0.005) / (0.015 - 0.005)) * 100;
                return (
                  <div
                    key={index}
                    className="bg-emerald-400 rounded-t"
                    style={{
                      height: `${Math.max(2, height)}%`,
                      width: `${100 / 20}%`,
                    }}
                  />
                );
              })}
            </div>
          </div>
        </div>
      </div>

      {/* Oracle Info */}
      <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
        <h3 className="text-lg font-semibold text-emerald-900 mb-4 flex items-center gap-2">
          Oracle Details
        </h3>
        
        <div className="space-y-3">
          <div className="flex justify-between items-center py-2 border-b border-emerald-100">
            <span className="text-sm text-emerald-600">Data Source</span>
            <span className="text-sm font-medium text-emerald-900">Reflector Network</span>
          </div>
          
          <div className="flex justify-between items-center py-2 border-b border-emerald-100">
            <span className="text-sm text-emerald-600">Update Frequency</span>
            <span className="text-sm font-medium text-emerald-900">Every 3 seconds</span>
          </div>
          
          <div className="flex justify-between items-center py-2 border-b border-emerald-100">
            <span className="text-sm text-emerald-600">Price Pairs</span>
            <span className="text-sm font-medium text-emerald-900">KALE/USD</span>
          </div>
          
          <div className="flex justify-between items-center py-2">
            <span className="text-sm text-emerald-600">Spike Threshold</span>
            <span className="text-sm font-medium text-emerald-900">±5%</span>
          </div>
        </div>

     
        <div className="mt-4 p-3 bg-green-50 border border-green-200 rounded-lg">
          <div className="flex items-center gap-2">
            <div className="w-2 h-2 bg-green-500 rounded-full animate-pulse" />
            <span className="text-sm font-medium text-green-700">Oracle Active</span>
          </div>
          <p className="text-xs text-green-600 mt-1">
            Receiving live price data from Stellar Reflector
          </p>
        </div>
      </div>

     
      <div className="bg-white rounded-xl p-6 shadow-lg border border-emerald-200">
        <h3 className="text-lg font-semibold text-emerald-900 mb-4 flex items-center gap-2">
          TWAP Analytics
        </h3>
        
        <div className="grid grid-cols-2 gap-4">
          <div>
            <p className="text-xs text-emerald-600">5-Min TWAP</p>
            <p className="text-lg font-bold text-emerald-900">
              ${(priceHistory.slice(-5).reduce((a, b) => a + b, 0) / Math.max(1, priceHistory.slice(-5).length)).toFixed(4)}
            </p>
          </div>
          
          <div>
            <p className="text-xs text-emerald-600">15-Min TWAP</p>
            <p className="text-lg font-bold text-emerald-900">
              ${(priceHistory.reduce((a, b) => a + b, 0) / Math.max(1, priceHistory.length)).toFixed(4)}
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
