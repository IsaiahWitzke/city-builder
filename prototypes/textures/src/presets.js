(function () {
  globalThis.TX.presets = {
    warm: {},
    pastel: {
      brick: { brick1: '#d98c6c', brick2: '#c97a5c', brick3: '#e39f80', jointColor: '#6b3a2c' },
      roof: { tile1: '#e2683c', tile2: '#d4572f', tile3: '#ef7f4f', lineColor: '#6a2a16' },
      plaster: { base: '#f4cbc3', base2: '#f5d1ca', edgeColor: '#a77a70' },
      timber: { beamColor: '#5b3a2a', beam2: '#694433', infill: '#f6e7c3', infill2: '#f1dfb5' },
      window: { frameColor: '#ffffff', glass: '#355a7a', glassLight: '#7ea6c8', shutterColor: '#5a86b8', sillColor: '#ffffff' },
      door: { door1: '#3f6e8c', door2: '#4a7b99', frameColor: '#ffffff' },
    },
    slate: {
      brick: { brick1: '#7a3b2e', brick2: '#6b3327', brick3: '#87463a', jointColor: '#2e1c18' },
      roof: { tile1: '#5b6670', tile2: '#4e5862', tile3: '#6a7680', lineColor: '#22282e', shadowAmount: 0.35 },
      plaster: { base: '#e9e4da', base2: '#e1dbcf', edgeColor: '#6f6a62' },
      timber: { beamColor: '#2f2a26', beam2: '#3a332e', infill: '#f2efe8', infill2: '#ebe7de', outlineColor: '#151210' },
      window: { frameColor: '#f0f0ea', glass: '#26323d', glassLight: '#5d7184', shutterColor: '#7a2f2f', sillColor: '#cfcac0' },
      door: { door1: '#2f4f3f', door2: '#38594a', frameColor: '#f0f0ea' },
    },
  };
})();
