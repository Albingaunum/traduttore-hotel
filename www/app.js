// Poker Solver Dashboard JavaScript

const API_BASE = window.location.origin;
let winRateChart = null;
let updateInterval = null;

// Initialize dashboard
document.addEventListener('DOMContentLoaded', () => {
    console.log('🎮 Poker Solver Dashboard initialized');
    initWinRateChart();
    startAutoUpdate();
});

// Start auto-updating data
function startAutoUpdate() {
    updateStats();
    updateHands();

    // Update every 2 seconds
    updateInterval = setInterval(() => {
        updateStats();
        updateHands();
    }, 2000);
}

// Fetch and update statistics
async function updateStats() {
    try {
        const response = await fetch(`${API_BASE}/api/stats`);
        if (!response.ok) {
            console.log('Waiting for game data...');
            return;
        }

        const data = await response.json();
        displayStats(data);
        updateWinRateChart(data);
    } catch (error) {
        console.error('Error fetching stats:', error);
    }
}

// Display statistics
function displayStats(data) {
    document.getElementById('player1-name').textContent = data.player1_name;
    document.getElementById('player2-name').textContent = data.player2_name;

    document.getElementById('player1-stack').textContent = data.player1_stack.toFixed(1);
    document.getElementById('player2-stack').textContent = data.player2_stack.toFixed(1);

    document.getElementById('player1-wins').textContent = `${data.player1_wins} wins (${(data.player1_wins / data.total_hands * 100).toFixed(1)}%)`;
    document.getElementById('player2-wins').textContent = `${data.player2_wins} wins (${(data.player2_wins / data.total_hands * 100).toFixed(1)}%)`;

    document.getElementById('total-hands').textContent = data.total_hands;
}

// Fetch and update hand history
async function updateHands() {
    try {
        const response = await fetch(`${API_BASE}/api/recent_hands`);
        if (!response.ok) return;

        const data = await response.json();
        displayHands(data.hands);
    } catch (error) {
        console.error('Error fetching hands:', error);
    }
}

// Display hand history
function displayHands(hands) {
    const container = document.getElementById('hands-list');

    if (!hands || hands.length === 0) {
        container.innerHTML = '<p class="empty-state">No hands played yet...</p>';
        return;
    }

    // Reverse to show most recent first
    const recentHands = [...hands].reverse();

    container.innerHTML = recentHands.map(hand => `
        <div class="hand-item">
            <div class="hand-number">Hand #${hand.hand_number}</div>
            <div class="hand-cards">
                ${hand.player1_hand} vs ${hand.player2_hand}
            </div>
            <div class="hand-actions">
                ${hand.actions.map(action =>
                    `${action.player}: ${action.action}${action.amount > 0 ? ` (${action.amount.toFixed(1)}bb)` : ''}`
                ).join(' → ')}
            </div>
            <div class="hand-result">
                Winner: <span class="winner">${hand.winner}</span> | Pot: ${hand.pot_size.toFixed(1)}bb
            </div>
        </div>
    `).join('');
}

// Initialize Win Rate Chart
function initWinRateChart() {
    const ctx = document.getElementById('winrate-chart');
    if (!ctx) return;

    winRateChart = new Chart(ctx, {
        type: 'line',
        data: {
            labels: [],
            datasets: [
                {
                    label: 'Player 1 Win %',
                    data: [],
                    borderColor: '#667eea',
                    backgroundColor: 'rgba(102, 126, 234, 0.1)',
                    tension: 0.4,
                    fill: true
                },
                {
                    label: 'Player 2 Win %',
                    data: [],
                    borderColor: '#764ba2',
                    backgroundColor: 'rgba(118, 75, 162, 0.1)',
                    tension: 0.4,
                    fill: true
                }
            ]
        },
        options: {
            responsive: true,
            maintainAspectRatio: false,
            plugins: {
                legend: {
                    position: 'top',
                },
                title: {
                    display: false
                }
            },
            scales: {
                y: {
                    beginAtZero: true,
                    max: 100,
                    ticks: {
                        callback: function(value) {
                            return value + '%';
                        }
                    }
                },
                x: {
                    display: true,
                    title: {
                        display: true,
                        text: 'Hands Played'
                    }
                }
            }
        }
    });
}

// Update Win Rate Chart
function updateWinRateChart(data) {
    if (!winRateChart) return;

    const totalHands = data.total_hands;
    const p1WinRate = (data.player1_wins / totalHands * 100) || 0;
    const p2WinRate = (data.player2_wins / totalHands * 100) || 0;

    // Only add data points every 10 hands to avoid cluttering
    if (totalHands % 10 === 0 || totalHands === 1) {
        winRateChart.data.labels.push(totalHands);
        winRateChart.data.datasets[0].data.push(p1WinRate);
        winRateChart.data.datasets[1].data.push(p2WinRate);

        // Keep only last 50 data points
        if (winRateChart.data.labels.length > 50) {
            winRateChart.data.labels.shift();
            winRateChart.data.datasets[0].data.shift();
            winRateChart.data.datasets[1].data.shift();
        }

        winRateChart.update('none'); // Update without animation for performance
    }
}

// Cleanup on page unload
window.addEventListener('beforeunload', () => {
    if (updateInterval) {
        clearInterval(updateInterval);
    }
});

// Export for debugging
window.pokersolver = {
    updateStats,
    updateHands,
    startAutoUpdate,
    stopAutoUpdate: () => clearInterval(updateInterval)
};
