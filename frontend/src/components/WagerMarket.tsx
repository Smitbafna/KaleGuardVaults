'use client';

import { useState, useEffect } from 'react';

interface WagerMarketProps {
  kalePrice: number;
  currentBalance: number;
}

interface Wager {
  id: string;
  prediction: string;
  amount: number;
  targetPrice: number;
  expiresAt: Date;
  status: 'active' | 'won' | 'lost';
}

export function WagerMarket({ kalePrice, currentBalance }: WagerMarketProps) {
  const [activeWagers, setActiveWagers] = useState<Wager[]>([]);
  const [wagerAmount, setWagerAmount] = useState('5');
  const [targetPrice, setTargetPrice] = useState((kalePrice * 1.05).toFixed(4));

  useEffect(() => {
    
    setActiveWagers(prev => prev.map(wager => {
      if (wager.status === 'active' && new Date() > wager.expiresAt) {
        const won = wager.prediction === 'higher' 
          ? kalePrice > wager.targetPrice 
          : kalePrice < wager.targetPrice;
        
        return { ...wager, status: won ? 'won' : 'lost' };
      }
      return wager;
    }));
  }, [kalePrice]);

  const createWager = (prediction: 'higher' | 'lower') => {
    const amount = parseFloat(wagerAmount);
    if (amount > 0 && amount <= currentBalance) {
      const newWager: Wager = {
        id: Date.now().toString(),
        prediction: `KALE ${prediction} than $${targetPrice}`,
        amount,
        targetPrice: parseFloat(targetPrice),
        expiresAt: new Date(Date.now() + 30000), 
        status: 'active'
      };
      
      setActiveWagers(prev => [...prev, newWager]);
    }
  };

  const totalWon = activeWagers
    .filter(w => w.status === 'won')
    .reduce((sum, w) => sum + w.amount * 1.5, 0); // 1.5x payout

  const totalLost = activeWagers
    .filter(w => w.status === 'lost')
    .reduce((sum, w) => sum + w.amount, 0);

  return (
    <div className="bg-gradient-to-br from-purple-50 to-pink-100 rounded-lg p-6 border border-purple-200">
      <h4 className="text-lg font-semibold text-purple-900 mb-4 flex items-center gap-2">
        🎲 Wager Market
      </h4>
      
      <div className="space-y-4">
        
     
        <div className="bg-white rounded-lg p-4">
          <h5 className="font-medium text-purple-900 mb-3">🎯 Create Price Prediction</h5>
          
          <div className="grid grid-cols-2 gap-3 mb-4">
            <div>
              <label className="block text-xs text-purple-600 mb-1">Wager Amount</label>
              <input
                type="number"
                value={wagerAmount}
                onChange={(e) => setWagerAmount(e.target.value)}
                className="w-full px-3 py-2 border border-purple-300 rounded text-sm focus:ring-2 focus:ring-purple-500"
                max={currentBalance}
              />
            </div>
            
            <div>
              <label className="block text-xs text-purple-600 mb-1">Target Price</label>
              <input
                type="number"
                step="0.0001"
                value={targetPrice}
                onChange={(e) => setTargetPrice(e.target.value)}
                className="w-full px-3 py-2 border border-purple-300 rounded text-sm focus:ring-2 focus:ring-purple-500"
              />
            </div>
          </div>

          <div className="flex gap-2 mb-3">
            <button
              onClick={() => createWager('higher')}
              disabled={parseFloat(wagerAmount) <= 0 || parseFloat(wagerAmount) > currentBalance}
              className="flex-1 bg-green-600 text-white py-2 px-3 rounded text-sm font-medium hover:bg-green-700 disabled:opacity-50 transition-colors"
            >
              📈 Price Goes Higher
            </button>
            
            <button
              onClick={() => createWager('lower')}
              disabled={parseFloat(wagerAmount) <= 0 || parseFloat(wagerAmount) > currentBalance}
              className="flex-1 bg-red-600 text-white py-2 px-3 rounded text-sm font-medium hover:bg-red-700 disabled:opacity-50 transition-colors"
            >
              📉 Price Goes Lower
            </button>
          </div>

          <p className="text-xs text-purple-600">
            Wagers resolve in 30 seconds. Winning pays 1.5x your stake.
          </p>
        </div>

        
        {activeWagers.length > 0 && (
          <div className="bg-white rounded-lg p-4">
            <h5 className="font-medium text-purple-900 mb-3">📊 Your Wagers</h5>
            
            <div className="space-y-2 max-h-32 overflow-y-auto">
              {activeWagers.slice(-3).map((wager) => (
                <div 
                  key={wager.id} 
                  className={`p-2 rounded text-xs border ${
                    wager.status === 'active' ? 'border-purple-200 bg-purple-50' :
                    wager.status === 'won' ? 'border-green-200 bg-green-50' :
                    'border-red-200 bg-red-50'
                  }`}
                >
                  <div className="flex justify-between items-center">
                    <span className="font-medium">{wager.prediction}</span>
                    <span className={`px-2 py-1 rounded-full text-xs ${
                      wager.status === 'active' ? 'bg-purple-200 text-purple-700' :
                      wager.status === 'won' ? 'bg-green-200 text-green-700' :
                      'bg-red-200 text-red-700'
                    }`}>
                      {wager.status === 'active' ? 'LIVE' : 
                       wager.status === 'won' ? `WON +${(wager.amount * 0.5).toFixed(1)}` : 
                       `LOST -${wager.amount}`}
                    </span>
                  </div>
                  <div className="text-purple-600 mt-1">
                    Stake: {wager.amount} KALE • Current: ${kalePrice.toFixed(4)}
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {/* Stats Summary */}
        <div className="bg-white rounded-lg p-4">
          <h5 className="font-medium text-purple-900 mb-3"> Wager Performance</h5>
          
          <div className="grid grid-cols-3 gap-4">
            <div className="text-center">
              <p className="text-lg font-bold text-green-600">+{totalWon.toFixed(1)}</p>
              <p className="text-xs text-purple-600">Won</p>
            </div>
            
            <div className="text-center">
              <p className="text-lg font-bold text-red-600">-{totalLost.toFixed(1)}</p>
              <p className="text-xs text-purple-600">Lost</p>
            </div>
            
            <div className="text-center">
              <p className="text-lg font-bold text-purple-900">{(totalWon - totalLost).toFixed(1)}</p>
              <p className="text-xs text-purple-600">Net P&L</p>
            </div>
          </div>
        </div>

       
        <div className="bg-purple-600 text-white rounded-lg p-3">
          <p className="text-sm font-medium mb-1">🎬 Demo Feature</p>
          <p className="text-xs">
            Stake small amounts on KALE price movements. Reflector Oracle provides resolution data!
          </p>
        </div>
      </div>
    </div>
  );
}
