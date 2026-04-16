export default function Home() {
  return (
    <main className="min-h-screen p-8">
      <div className="max-w-6xl mx-auto">
        <h1 className="text-4xl font-bold mb-8">YieldMirror</h1>
        <p className="text-xl mb-8 text-gray-400">
          Synthetic Yield Replication Protocol on Stellar
        </p>
        
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
          <div className="p-6 border rounded-lg">
            <h2 className="text-xl font-semibold mb-2">Synthetic Pool</h2>
            <p className="text-gray-400">Open leveraged yield positions</p>
          </div>
          <div className="p-6 border rounded-lg">
            <h2 className="text-xl font-semibold mb-2">Oracle</h2>
            <p className="text-gray-400">Real-time yield data feeds</p>
          </div>
          <div className="p-6 border rounded-lg">
            <h2 className="text-xl font-semibold mb-2">Liquidity</h2>
            <p className="text-gray-400">Provide collateral, earn yield</p>
          </div>
          <div className="p-6 border rounded-lg">
            <h2 className="text-xl font-semibold mb-2">Replication</h2>
            <p className="text-gray-400">Mirror strategies without lockup</p>
          </div>
        </div>
      </div>
    </main>
  )
}
