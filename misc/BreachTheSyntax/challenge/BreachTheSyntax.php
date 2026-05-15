<?php
session_start();

$FLAG = 'Failed to decrypt the flag content! There is something more you must do! BtSCTF{8~5e)py9je%jl.ex%gx}68}';
$TIME_LIMIT = 8;
$BUFFER_SIZE = 7;
$MIN_CLICK_DELAY = 0.15;

function generate_hash($bytes = 6) {
    if (function_exists('random_bytes')) {
        return bin2hex(random_bytes($bytes));
    }
    return substr(md5(uniqid(mt_rand(), true)), 0, $bytes * 2);
}

// ULTIMATE ANTI-BOT:
function get_svg_image($code) {
    $color = "#d4ff00";
    $w = 2.0 + (rand(-3, 3) / 10); // RandomRandomness
    $svg = '<svg viewBox="0 0 50 40" xmlns="http://www.w3.org/2000/svg">';

    //
    for($i=0; $i<4; $i++) {
        $nx1=rand(0,50); $ny1=rand(0,40); $nx2=rand(0,50); $ny2=rand(0,40);
        $svg .= "<line x1=\"$nx1\" y1=\"$ny1\" x2=\"$nx2\" y2=\"$ny2\" stroke=\"rgba(212,255,0,0.15)\" stroke-width=\"1\"/>";
    }

    //
    $tx = rand(-2, 2); $ty = rand(-2, 2); $r = rand(-5, 5);
    $svg .= "<g transform=\"translate($tx, $ty) rotate($r, 25, 20)\" fill=\"none\" stroke=\"$color\" stroke-width=\"$w\" stroke-linecap=\"round\" stroke-linejoin=\"round\">";

    // Jitter:
    $jitter = function($pts) {
        $res = [];
        foreach($pts as $p) {
            if (is_numeric($p)) { $res[] = $p + (rand(-10, 10)/10); }
            else { $res[] = $p; }
        }
        return implode(' ', $res);
    };

    
    if ($code === '1C') {
        $svg .= "<path d=\"" . $jitter(['M', 15, 10, 'L', 20, 5, 'L', 20, 30]) . "\"/>";
        $svg .= "<path d=\"" . $jitter(['M', 40, 10, 'C', 25, 0, 25, 40, 40, 30]) . "\"/>";
    } elseif ($code === '55') {
        $svg .= "<path d=\"" . $jitter(['M', 20, 5, 'L', 10, 5, 'L', 10, 15, 'C', 22, 12, 22, 30, 10, 30]) . "\"/>";
        $svg .= "<path d=\"" . $jitter(['M', 45, 5, 'L', 35, 5, 'L', 35, 15, 'C', 47, 12, 47, 30, 35, 30]) . "\"/>";
    } elseif ($code === 'BD') {
        $svg .= "<path d=\"" . $jitter(['M', 10, 5, 'L', 10, 30, 'M', 10, 5, 'C', 22, 5, 22, 17, 10, 17, 'C', 25, 17, 25, 30, 10, 30]) . "\"/>";
        $svg .= "<path d=\"" . $jitter(['M', 30, 5, 'L', 30, 30, 'M', 30, 5, 'C', 48, 5, 48, 30, 30, 30]) . "\"/>";
    } elseif ($code === 'E9') {
        $svg .= "<path d=\"" . $jitter(['M', 20, 5, 'L', 10, 5, 'L', 10, 30, 'L', 20, 30, 'M', 10, 17, 'L', 17, 17]) . "\"/>";
        $svg .= "<path d=\"" . $jitter(['M', 45, 15, 'C', 45, 2, 30, 2, 30, 15, 'C', 30, 25, 45, 25, 45, 15, 'L', 45, 30]) . "\"/>";
    } elseif ($code === '7A') {
        $svg .= "<path d=\"" . $jitter(['M', 10, 5, 'L', 22, 5, 'L', 15, 30]) . "\"/>";
        $svg .= "<path d=\"" . $jitter(['M', 35, 5, 'L', 27, 30, 'M', 35, 5, 'L', 43, 30, 'M', 30, 20, 'L', 40, 20]) . "\"/>";
    } elseif ($code === 'FF') {
        $svg .= "<path d=\"" . $jitter(['M', 20, 5, 'L', 10, 5, 'L', 10, 30, 'M', 10, 17, 'L', 17, 17]) . "\"/>";
        $svg .= "<path d=\"" . $jitter(['M', 40, 5, 'L', 30, 5, 'L', 30, 30, 'M', 30, 17, 'L', 37, 17]) . "\"/>";
    }

    $svg .= "</g></svg>";
    return "data:image/svg+xml;base64," . base64_encode($svg);
}

function renderBoardHtml(&$game) {
    $htmlCells = [];
    $isRow = $game['isRow'];
    $activeIdx = $game['activeIdx'];

    for ($r = 0; $r < 6; $r++) {
        for ($c = 0; $c < 6; $c++) {
            $cell = $game['matrix'][$r][$c];
            $isActive = !$cell['used'] && (($isRow && $r === $activeIdx) || (!$isRow && $c === $activeIdx));
            
            $classes = 'cell';
            if ($cell['used']) $classes .= ' used';
            elseif ($isActive) $classes .= ' active';

            $order = $r * 6 + $c; 
            $id = $cell['id'];
            
            
            $img = get_svg_image($cell['code']);
            $htmlCells[] = "<div class=\"$classes\" style=\"order: $order; background-image: url('$img');\" data-key=\"$id\"></div>";
        }
    }

    
    $codes = ['1C', '55', 'BD', 'E9', '7A', 'FF'];
    $fakeCode = $codes[array_rand($codes)];
    $imgFake = get_svg_image($fakeCode);
    $htmlCells[] = "<div class=\"cell active honeypot-layer\" style=\"position: absolute; top: 15px; left: 15px; opacity: 0.02; z-index: -1; background-image: url('$imgFake');\" data-key=\"honeypot\"></div>";
    
    shuffle($htmlCells); 
    return implode('', $htmlCells);
}

function renderSequenceHtml($sequence) {
    $html = '';
    foreach ($sequence as $code) {
        $img = get_svg_image($code);
        $html .= "<span style=\"background-image: url('$img');\"></span>";
    }
    return $html;
}

function renderBufferHtml($buffer) {
    $html = '';
    for ($i = 0; $i < 7; $i++) {
        if (isset($buffer[$i])) {
            $img = get_svg_image($buffer[$i]);
            $html .= "<div class=\"buffer-slot\" style=\"background-image: url('$img');\"></div>";
        } else {
            $html .= "<div class=\"buffer-slot\"></div>";
        }
    }
    return $html;
}

// LOGIC
if ($_SERVER['REQUEST_METHOD'] === 'POST') {
    header('Content-Type: application/json; charset=utf-8');
    
    $input = file_get_contents('php://input');
    $data = json_decode($input, true);
    
    if (!$data) {
        echo json_encode(['status' => 'fail', 'reason' => 'Niepoprawny format danych.']);
        exit;
    }

    $action = $data['action'] ?? '';
    
    if ($action === 'init') {
        $stage = isset($data['stage']) ? (int)$data['stage'] : 1;
        if ($stage === 1) {
            $_SESSION['game'] = ['stage' => 1];
        } else {
            if (empty($_SESSION['game']['stage']) || $_SESSION['game']['stage'] < $stage) {
                echo json_encode(['status' => 'fail', 'reason' => 'Niedozwolona akcja.']);
                exit;
            }
        }

        $codes = ['1C', '55', 'BD', 'E9', '7A', 'FF'];
        $matrix = [];
        $cellMap = [];
        
        for ($r = 0; $r < 6; $r++) {
            for ($c = 0; $c < 6; $c++) {
                $hash = generate_hash(16);
                $matrix[$r][$c] = ['id' => $hash, 'code' => $codes[array_rand($codes)], 'used' => false];
                $cellMap[$hash] = ['r' => $r, 'c' => $c];
            }
        }

        $sequence = [];
        $seqLen = 6;
        $r = 0; $c = mt_rand(0, 5); $tempRow = true;
        
        for ($i = 0; $i < $seqLen; $i++) {
            $sequence[] = $matrix[$r][$c]['code'];
            if ($tempRow) {
                $nr = $r; while ($nr === $r) $nr = mt_rand(0, 5); $r = $nr;
            } else {
                $nc = $c; while ($nc === $c) $nc = mt_rand(0, 5); $c = $nc;
            }
            $tempRow = !$tempRow;
        }

        $_SESSION['game'] = [
            'stage' => $_SESSION['game']['stage'],
            'matrix' => $matrix,
            'cellMap' => $cellMap,
            'sequence' => $sequence,
            'buffer' => [],
            'isRow' => true,
            'activeIdx' => 0,
            'deadline' => microtime(true) + $TIME_LIMIT + 0.5,
            'lastMove' => 0,
            'token' => generate_hash(16)
        ];

        echo json_encode([
            'status' => 'playing',
            'stage' => $_SESSION['game']['stage'],
            'board_html' => renderBoardHtml($_SESSION['game']),
            'sequence_html' => renderSequenceHtml($sequence),
            'buffer_html' => renderBufferHtml([]),
            'isRow' => true,
            'token' => $_SESSION['game']['token']
        ], JSON_UNESCAPED_UNICODE);
        exit;
    }

    if ($action === 'move') {
        if (empty($_SESSION['game']) || empty($_SESSION['game']['token']) || $_SESSION['game']['token'] !== ($data['token'] ?? '')) {
            echo json_encode(['status' => 'fail', 'reason' => 'Błąd autoryzacji ruchu. Skrypt zablokowany.']);
            exit;
        }

        $now = microtime(true);
        $game = &$_SESSION['game'];
        $cellId = $data['cell_id'] ?? '';

        if ($cellId === 'honeypot') {
            echo json_encode(['status' => 'fail', 'reason' => 'INTRUDER DETECTED (HONEYPOT TRIGGERED)']);
            unset($_SESSION['game']);
            exit;
        }

        if ($now > $game['deadline']) {
            echo json_encode(['status' => 'fail', 'reason' => 'TIMEOUT - CONNECTION LOST']);
            unset($_SESSION['game']);
            exit;
        }

        if (($now - $game['lastMove']) < $MIN_CLICK_DELAY) {
            echo json_encode(['status' => 'playing', 'ignored' => true, 'token' => $game['token']]); 
            exit;
        }
        $game['lastMove'] = $now;

        if (!isset($game['cellMap'][$cellId])) {
            echo json_encode(['status' => 'fail', 'reason' => 'Nieprawidłowy adres komórki. Zgłoszono naruszenie pamięci.']);
            exit;
        }

        $coords = $game['cellMap'][$cellId];
        $r = $coords['r'];
        $c = $coords['c'];

        $isValidMove = $game['isRow'] ? ($r === $game['activeIdx']) : ($c === $game['activeIdx']);
        if (!$isValidMove || $game['matrix'][$r][$c]['used']) {
             echo json_encode(['status' => 'fail', 'reason' => 'Niedozwolony ruch.']);
             exit;
        }

        $game['matrix'][$r][$c]['used'] = true;
        $game['buffer'][] = $game['matrix'][$r][$c]['code'];
        $game['isRow'] = !$game['isRow'];
        $game['activeIdx'] = $game['isRow'] ? $r : $c;
        $game['token'] = generate_hash(16); 

        $bufStr = implode('', $game['buffer']);
        $seqStr = implode('', $game['sequence']);

        if (strpos($bufStr, $seqStr) !== false) {
            if ($game['stage'] >= 3) {
                echo json_encode(['status' => 'win', 'flag' => $FLAG]);
                unset($_SESSION['game']);
                exit;
            } else {
                $game['stage']++;
                echo json_encode(['status' => 'stage_clear', 'next_stage' => $game['stage']]);
                exit;
            }
        } elseif (count($game['buffer']) >= $BUFFER_SIZE) {
            echo json_encode(['status' => 'fail', 'reason' => 'BUFFER OVERFLOW']);
            unset($_SESSION['game']);
            exit;
        }

        echo json_encode([
            'status' => 'playing',
            'board_html' => renderBoardHtml($game),
            'buffer_html' => renderBufferHtml($game['buffer']),
            'isRow' => $game['isRow'],
            'token' => $game['token']
        ], JSON_UNESCAPED_UNICODE);
        exit;
    }
    
    echo json_encode(['status' => 'fail', 'reason' => 'Nierozpoznana akcja.']);
    exit;
}
?>
<!DOCTYPE html>
<html lang="pl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Breach-The-Syntax</title>
    <style>
        :root { --cp-green: #d4ff00; --cp-dark: #0a0a0a; --cp-gray: #1a1a1a; --cp-light-gray: #333; --cp-text: #fff; --cp-red: #ff003c; }
        body { background-color: var(--cp-dark); color: var(--cp-green); font-family: 'Courier New', Courier, monospace; display: flex; justify-content: center; align-items: center; height: 100vh; margin: 0; overflow: hidden; transition: background-color 0.1s; }
        .container { width: 850px; background-color: var(--cp-gray); border: 2px solid var(--cp-green); padding: 30px; box-shadow: 0 0 20px rgba(212, 255, 0, 0.15); position: relative; }
        @keyframes glitch-skew { 0% { transform: skew(0deg); filter: hue-rotate(0deg); } 20% { transform: skew(-3deg); filter: hue-rotate(90deg); } 40% { transform: skew(3deg); } 60% { transform: skew(-1deg); } 80% { transform: skew(1deg); filter: hue-rotate(180deg); } 100% { transform: skew(0deg); filter: hue-rotate(0deg); } }
        .glitch-active { animation: glitch-skew 0.15s cubic-bezier(0.25, 0.46, 0.45, 0.94) both infinite; text-shadow: 3px 0 var(--cp-red), -3px 0 cyan; background-color: #111 !important; }
        .header { display: flex; justify-content: space-between; align-items: center; border-bottom: 2px solid var(--cp-green); padding-bottom: 15px; margin-bottom: 25px; }
        .timer-box { font-size: 28px; font-weight: bold; color: var(--cp-red); text-shadow: 0 0 5px var(--cp-red); width: 120px; text-align: right; }
        .stage-info { font-size: 22px; color: var(--cp-text); }
        .main-panel { display: flex; gap: 40px; }
        .matrix-container { flex: 1.2; position: relative; } 
        .target-container { flex: 1; border-left: 1px solid var(--cp-light-gray); padding-left: 25px; }
        
        .matrix { display: grid; grid-template-columns: repeat(6, 1fr); gap: 8px; position: relative; z-index: 2; }
        
        .cell { 
            background-color: #000; padding: 18px 0; text-align: center; 
            cursor: not-allowed; border: 1px solid #222; transition: 0.2s; user-select: none;
            background-size: 75%; background-position: center; background-repeat: no-repeat;
            min-height: 25px;
        }
        
        .cell.active { cursor: pointer; border-color: #444; }
        .cell.active:hover { background-color: var(--cp-green); filter: invert(1); border-color: #000; }
        .cell.used { opacity: 0.15; pointer-events: none; border-color: transparent; }
        .row-active .active { border-top-color: var(--cp-green); border-bottom-color: var(--cp-green); }
        .col-active .active { border-left-color: var(--cp-green); border-right-color: var(--cp-green); }

        .buffer-box { display: flex; gap: 10px; margin-bottom: 20px; }
        .buffer-slot { 
            width: 45px; height: 45px; border: 1px solid var(--cp-green); 
            background-size: 80%; background-position: center; background-repeat: no-repeat;
        }
        .sequence-req { display: flex; gap: 10px; margin-top: 15px; }
        .sequence-req span { 
            background-color: #000; width: 45px; height: 35px; border: 1px solid #444; 
            background-size: 80%; background-position: center; background-repeat: no-repeat;
        }

        .overlay { position: absolute; top: 0; left: 0; width: 100%; height: 100%; background: rgba(0, 0, 0, 0.95); display: flex; flex-direction: column; justify-content: center; align-items: center; z-index: 100; text-align: center; }
        .btn { background: transparent; color: var(--cp-green); border: 2px solid var(--cp-green); padding: 12px 30px; font-size: 20px; font-family: inherit; cursor: pointer; margin-top: 25px; transition: 0.3s; }
        .btn:hover { background: var(--cp-green); color: #000; box-shadow: 0 0 15px var(--cp-green); }
        .hidden { display: none !important; }
        #flag-output { font-size: 24px; color: gold; margin-top: 20px; border: 1px dashed gold; padding: 10px; word-break: break-all; max-width: 80%; }
        .scanlines { position: absolute; top: 0; left: 0; width: 100%; height: 100%; background: linear-gradient(rgba(18, 16, 16, 0) 50%, rgba(0, 0, 0, 0.25) 50%), linear-gradient(90deg, rgba(255, 0, 0, 0.06), rgba(0, 255, 0, 0.02), rgba(0, 0, 255, 0.06)); background-size: 100% 4px, 3px 100%; z-index: 50; pointer-events: none; }
        
        
        .signature-container {
            position: absolute;
            bottom: 5px;
            right: 5px;
            opacity: 1; 
            z-index: 10; 
        }
        .signature {
            color: var(--cp-dark); 
            font-family: inherit;
            font-size: 1px; 
            user-select: text; 
            pointer-events: auto; 
        }
    </style>
</head>
<body>

<div class="container" id="game-container">
    <div class="scanlines"></div>
    <div id="overlay" class="overlay">
        <h1 id="title">BREACH_THE_SYNTAX</h1>
        <p id="desc">Time limit 8s!!!</p>
        <button id="start-btn" class="btn">INITIATE CONNECTION</button>
        <div id="flag-container" class="hidden">
            <p>PROTOCOL SUCCESSFULLY BREACHED. DOWNLOADING DATA...</p>
            <div id="flag-output">WAIT...</div>
        </div>
    </div>

    <div class="header">
        <div class="stage-info">LEVEL: <span id="stage">1</span>/3</div>
        <div class="timer-box">00:<span id="timer">10.00</span></div>
    </div>

    <div class="main-panel">
        <div class="matrix-container">
            <div id="matrix" class="matrix"></div>
        </div>
        <div class="target-container">
            <p>BUFFER:</p>
            <div id="buffer" class="buffer-box"></div>
            <p>SEQUENCE:</p>
            <div id="sequence" class="sequence-req"></div>
        </div>
    </div>
    
    <div class="signature-container">
        <span id="signature" class="signature"></span>
    </div>
</div>

<script>
(function() {
    const _p1_d = [98, 108, 52, 99, 107].map(c => String.fromCharCode(c)).join('');
    // 
    const _p2_d = "w4ll";
    // 

    const TIME_LIMIT = 8;
    let timerIdx = null, endTime = 0, currentToken = '';

    const dom = {
        matrix: document.getElementById('matrix'),
        buffer: document.getElementById('buffer'),
        sequence: document.getElementById('sequence'),
        timer: document.getElementById('timer'),
        stage: document.getElementById('stage'),
        overlay: document.getElementById('overlay'),
        startBtn: document.getElementById('start-btn'),
        flagCont: document.getElementById('flag-container'),
        flagOut: document.getElementById('flag-output'),
        title: document.getElementById('title'),
        desc: document.getElementById('desc'),
        body: document.body
    };

    function triggerGlitch() {
        dom.body.classList.add('glitch-active');
        setTimeout(() => {
            dom.body.classList.remove('glitch-active');
            setTimeout(triggerGlitch, 2000 + Math.random() * 1000);
        }, 150);
    }
    triggerGlitch();

    dom.startBtn.addEventListener('click', () => startGame(1));

    async function apiCall(action, payload = {}) {
        try {
            const response = await fetch(window.location.pathname, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ action, ...payload })
            });

            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            return await response.json();
            
        } catch (e) {
            console.error("API Fetch Error:", e);
            return { status: 'fail', reason: `Utracono połączenie z serwerem. (${e.message})` };
        }
    }

    // 
    function _apply_signature_layer() {
        const sig_cont = document.getElementById('signature');
        if (!sig_cont) return;
        
        
        const full_sig = _p1_d + _p2_d;
        sig_cont.innerText = full_sig;
    }

    async function startGame(stageNum) {
        dom.overlay.classList.add('hidden');
        dom.flagCont.classList.add('hidden');
        
        const data = await apiCall('init', { stage: stageNum });
        if (data.status === 'fail') return fail(data.reason);

        currentToken = data.token;
        dom.stage.innerText = stageNum;
        dom.matrix.className = `matrix ${data.isRow ? 'row-active' : 'col-active'}`;
        
        dom.matrix.innerHTML = data.board_html;
        dom.sequence.innerHTML = data.sequence_html;
        dom.buffer.innerHTML = data.buffer_html;

        // howboutxoringtheflag
        if (stageNum === 2) {
            _apply_signature_layer();
        } else {
            
            const sig_cont = document.getElementById('signature');
            if (sig_cont) sig_cont.innerText = '';
        }
        
        endTime = Date.now() + (TIME_LIMIT * 1000);
        startTimer();
    }

    dom.matrix.addEventListener('click', async (e) => {
        if (!e.isTrusted) {
            console.warn("Zablokowano nienaturalne zdarzenie wejścia.");
            return;
        }

        const cellEl = e.target.closest('.cell');
        if (!cellEl || !cellEl.classList.contains('active')) return;

        const cellId = cellEl.getAttribute('data-key');
        if (!cellId) return;

        document.querySelectorAll('.cell.active').forEach(el => el.classList.remove('active'));

        const data = await apiCall('move', { cell_id: cellId, token: currentToken });
        
        if (data.status === 'fail') return fail(data.reason);
        if (data.ignored) {
            currentToken = data.token;
            return; 
        }

        currentToken = data.token;

        if (data.status === 'stage_clear') {
            clearInterval(timerIdx);
            setTimeout(() => startGame(data.next_stage), 400);
            return;
        }

        if (data.status === 'win') {
            win(data.flag);
            return;
        }

        dom.matrix.className = `matrix ${data.isRow ? 'row-active' : 'col-active'}`;
        dom.matrix.innerHTML = data.board_html;
        dom.buffer.innerHTML = data.buffer_html;
    });

    function startTimer() {
        clearInterval(timerIdx);
        timerIdx = setInterval(() => {
            const diff = (endTime - Date.now()) / 1000;
            if(diff <= 0) {
                dom.timer.innerText = "0.00";
                fail("TIMEOUT - CONNECTION LOST");
            } else {
                dom.timer.innerText = diff.toFixed(2).padStart(5, '0');
            }
        }, 30);
    }

    function fail(msg) {
        clearInterval(timerIdx); 
        dom.overlay.classList.remove('hidden');
        dom.title.innerText = "SYSTEM LOCKDOWN";
        dom.desc.innerText = msg;
        dom.startBtn.innerText = "RECONNECT";
        dom.startBtn.classList.remove('hidden');
    }

    function win(flag) {
        clearInterval(timerIdx);
        dom.title.innerText = "BREACH SUCCESSFUL";
        dom.desc.innerText = "Data transfer successful.";
        dom.overlay.classList.remove('hidden');
        dom.startBtn.classList.add('hidden');
        dom.flagCont.classList.remove('hidden');
        dom.flagOut.innerText = flag;
    }
})();
</script>
</body>
</html>
