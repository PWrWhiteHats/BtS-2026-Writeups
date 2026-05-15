# [PL] Breach The Syntax
Zadanie bazowane na minigierce z cp2077 - wersja trudna.

## 1. Klucz
Kod źródłowy strony zawiera
```javascript
const _p1_d = [98, 108, 52, 99, 107].map(c => String.fromCharCode(c)).join('');
const _p2_d = "w4ll";
```
co przekłada się po prostu na klucz `bl4ckw4ll` potrzebny później do - według komentarza `// howboutxoringtheflag` - zxorowania flagi.

## 2. Przejście gry

### a) Autosolver
Po kilku promptach albo jednej zarwanej nocy, możliwym jest otrzymanie skryptu, który po wklejeniu do konsoli automatycznie przechodzi grę (zwykle).

Przykładowy skrypt:
```javascript
(async function runAutosolver() {
    console.log("[Autosolver] Initializing...");

    const sleep = (ms) => new Promise(resolve => setTimeout(resolve, ms));

    const apiCall = async (action, payload = {}, retries = 3) => {
        for(let i = 0; i < retries; i++) {
            try {
                const response = await fetch(window.location.pathname, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ action, ...payload })
                });
                return await response.json();
            } catch(e) {
                console.warn(`[Autosolver] Network error, retrying...`);
                await sleep(400);
            }
        }
        return { status: 'fail' };
    };

    function getShapeSignature(bgString) {
        const match = bgString.match(/base64,([^"'\)]+)/);
        if (!match) return "UNKNOWN";
        try {
            const svgText = atob(match[1]);
            const doc = new DOMParser().parseFromString(svgText, "image/svg+xml");
            return Array.from(doc.querySelectorAll('path'))
                        .map(p => (p.getAttribute('d') || '').replace(/[^a-zA-Z]/g, ''))
                        .join('-');
        } catch (e) {
            return "ERROR";
        }
    }

    function parseBoard(html) {
        const doc = new DOMParser().parseFromString(html, 'text/html');
        return Array.from(doc.querySelectorAll('.cell')).map((el) => {
            const bg = el.style.backgroundImage || window.getComputedStyle(el).backgroundImage;
            const orderVal = el.style.order || el.style.getPropertyValue('order');
            const trueIndex = orderVal ? parseInt(orderVal, 10) : 0;
            return { 
                id: el.getAttribute('data-key'), 
                val: getShapeSignature(bg), 
                row: Math.floor(trueIndex / 6), 
                col: trueIndex % 6, 
                active: el.classList.contains('active') 
            };
        });
    }

    function parseSequence(html) {
        const doc = new DOMParser().parseFromString(html, 'text/html');
        return Array.from(doc.body.children).map(el => getShapeSignature(el.style.backgroundImage));
    }

    function parseBuffer(html) {
        const doc = new DOMParser().parseFromString(html, 'text/html');
        return doc.body.children.length || 5; 
    }

    function findPath(board, sequence, maxMoves, isRowInit) {
        let bestPath = null;
        let startCells = board.filter(c => c.active);
        if (startCells.length === 0) startCells = board.filter(c => isRowInit ? c.row === 0 : c.col === 0);

        function dfs(currentCell, visited, pathValues, pathIds, nextIsRow) {
            if (bestPath) return;

            let seqFound = false;
            for (let i = 0; i <= pathValues.length - sequence.length; i++) {
                let match = true;
                for (let j = 0; j < sequence.length; j++) {
                    if (pathValues[i+j] !== sequence[j]) { match = false; break; }
                }
                if (match) { seqFound = true; break; }
            }

            if (seqFound) { bestPath = [...pathIds]; return; }
            if (pathValues.length >= maxMoves) return;

            let nextCells = board.filter(c => !visited.has(c.id) && (nextIsRow ? c.row === currentCell.row : c.col === currentCell.col));
            for (let next of nextCells) {
                visited.add(next.id);
                pathValues.push(next.val);
                pathIds.push(next.id);
                dfs(next, visited, pathValues, pathIds, !nextIsRow);
                pathIds.pop();
                pathValues.pop();
                visited.delete(next.id);
            }
        }

        for (let start of startCells) {
            dfs(start, new Set([start.id]), [start.val], [start.id], !isRowInit);
            if (bestPath) return bestPath;
        }
        return null;
    }

    let currentStage = 1;

    while (currentStage <= 3) {
        console.log(`[Autosolver] Starting stage ${currentStage}`);
        let data = await apiCall('init', { stage: currentStage });

        if (data.status === 'fail') {
            console.error("[Autosolver] Initialization failed. Retrying...");
            await sleep(1000);
            continue;
        }

        const board = parseBoard(data.board_html);
        const sequence = parseSequence(data.sequence_html);
        const maxMoves = parseBuffer(data.buffer_html);

        let path = findPath(board, sequence, maxMoves, data.isRow);

        if (!path) {
            console.warn(`[Autosolver] No path found. Restarting stage...`);
            await sleep(500);
            continue;
        }

        console.log(`[Autosolver] Path found (${path.length} moves). Executing...`);

        let stageSuccess = false;
        let token = data.token;

        for (let i = 0; i < path.length; i++) {
            await sleep(150 + Math.floor(Math.random() * 100)); 
            
            data = await apiCall('move', { cell_id: path[i], token });
            token = data.token; 
            
            if (data.status === 'fail') {
                console.warn("[Autosolver] Move rejected. Restarting stage...");
                break;
            }
            if (data.ignored) continue; 
            
            if (data.status === 'stage_clear') {
                console.log(`[Autosolver] Stage ${currentStage} cleared.`);
                currentStage = data.next_stage || currentStage + 1; 
                stageSuccess = true;
                await sleep(600); 
                break; 
            }
            
            if (data.status === 'win') {
                console.log(`[Autosolver] Process completed.`);
                
                const rawFlag = data.flag; 
                console.log(`[Autosolver] Flag: ${rawFlag}`);
                
                const overlay = document.getElementById('overlay');
                if(overlay) {
                    overlay.classList.remove('hidden');
                    
                    const flagContainer = document.getElementById('flag-container');
                    if(flagContainer) flagContainer.classList.remove('hidden');
                    
                    const startBtn = document.getElementById('start-btn');
                    if(startBtn) startBtn.classList.add('hidden');
                    
                    const title = document.getElementById('title');
                    if(title) title.innerText = "SUCCESS";
                    
                    const flagOutput = document.getElementById('flag-output');
                    if(flagOutput) {
                        flagOutput.innerText = rawFlag;
                    }
                }
                return;
            }
        }
        
        if (!stageSuccess && data.status !== 'win') {
            await sleep(500);
        }
    }
})();
```
I po odpaleniu pokazuje się okienko wygranej, w którym ukryta jest flaga `BtSCTF{8~5e)py9je%jl.ex%gx}68}`

### b) Git gud
Z odpowiednio szybką głową oraz ręką (i/albo wieloma próbami) można przejść i dostać flagę bez żadnych skryptów.

## 3. XOR
Jak już mamy flagę i klucz to wystarczy je zxorować. Można to przykładowo zrobić na stronce Cyberchef.

https://gchq.github.io/CyberChef/#recipe=XOR(%7B'option':'Hex','string':'bl4ckw4ll'%7D,'Standard',false)&input=OH41ZSlweTlqZSVqbC5leCVneH02OA

Ostateczna flaga: `BtSCTF{321netrunningbasics123}`
---

# [ENG] Breach The Syntax
Challenge based on minigame from cp2077 - difficulty hard.

## 1. The key
Web source code contains
```javascript
const _p1_d = [98, 108, 52, 99, 107].map(c => String.fromCharCode(c)).join('');
const _p2_d = "w4ll";
```
which is just a key `bl4ckw4ll` that will be needed later to - based on a comment `// howboutxoringtheflag` - xor the flag.

## 2. Beating the game

### a) Autosolver
After a few prompts or one productively spent night it is possible to get a script that after pasting to console (often) automatically beats the game. 

Example script:
```javascript
(async function runAutosolver() {
    console.log("[Autosolver] Initializing...");

    const sleep = (ms) => new Promise(resolve => setTimeout(resolve, ms));

    const apiCall = async (action, payload = {}, retries = 3) => {
        for(let i = 0; i < retries; i++) {
            try {
                const response = await fetch(window.location.pathname, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ action, ...payload })
                });
                return await response.json();
            } catch(e) {
                console.warn(`[Autosolver] Network error, retrying...`);
                await sleep(400);
            }
        }
        return { status: 'fail' };
    };

    function getShapeSignature(bgString) {
        const match = bgString.match(/base64,([^"'\)]+)/);
        if (!match) return "UNKNOWN";
        try {
            const svgText = atob(match[1]);
            const doc = new DOMParser().parseFromString(svgText, "image/svg+xml");
            return Array.from(doc.querySelectorAll('path'))
                        .map(p => (p.getAttribute('d') || '').replace(/[^a-zA-Z]/g, ''))
                        .join('-');
        } catch (e) {
            return "ERROR";
        }
    }

    function parseBoard(html) {
        const doc = new DOMParser().parseFromString(html, 'text/html');
        return Array.from(doc.querySelectorAll('.cell')).map((el) => {
            const bg = el.style.backgroundImage || window.getComputedStyle(el).backgroundImage;
            const orderVal = el.style.order || el.style.getPropertyValue('order');
            const trueIndex = orderVal ? parseInt(orderVal, 10) : 0;
            return { 
                id: el.getAttribute('data-key'), 
                val: getShapeSignature(bg), 
                row: Math.floor(trueIndex / 6), 
                col: trueIndex % 6, 
                active: el.classList.contains('active') 
            };
        });
    }

    function parseSequence(html) {
        const doc = new DOMParser().parseFromString(html, 'text/html');
        return Array.from(doc.body.children).map(el => getShapeSignature(el.style.backgroundImage));
    }

    function parseBuffer(html) {
        const doc = new DOMParser().parseFromString(html, 'text/html');
        return doc.body.children.length || 5; 
    }

    function findPath(board, sequence, maxMoves, isRowInit) {
        let bestPath = null;
        let startCells = board.filter(c => c.active);
        if (startCells.length === 0) startCells = board.filter(c => isRowInit ? c.row === 0 : c.col === 0);

        function dfs(currentCell, visited, pathValues, pathIds, nextIsRow) {
            if (bestPath) return;

            let seqFound = false;
            for (let i = 0; i <= pathValues.length - sequence.length; i++) {
                let match = true;
                for (let j = 0; j < sequence.length; j++) {
                    if (pathValues[i+j] !== sequence[j]) { match = false; break; }
                }
                if (match) { seqFound = true; break; }
            }

            if (seqFound) { bestPath = [...pathIds]; return; }
            if (pathValues.length >= maxMoves) return;

            let nextCells = board.filter(c => !visited.has(c.id) && (nextIsRow ? c.row === currentCell.row : c.col === currentCell.col));
            for (let next of nextCells) {
                visited.add(next.id);
                pathValues.push(next.val);
                pathIds.push(next.id);
                dfs(next, visited, pathValues, pathIds, !nextIsRow);
                pathIds.pop();
                pathValues.pop();
                visited.delete(next.id);
            }
        }

        for (let start of startCells) {
            dfs(start, new Set([start.id]), [start.val], [start.id], !isRowInit);
            if (bestPath) return bestPath;
        }
        return null;
    }

    let currentStage = 1;

    while (currentStage <= 3) {
        console.log(`[Autosolver] Starting stage ${currentStage}`);
        let data = await apiCall('init', { stage: currentStage });

        if (data.status === 'fail') {
            console.error("[Autosolver] Initialization failed. Retrying...");
            await sleep(1000);
            continue;
        }

        const board = parseBoard(data.board_html);
        const sequence = parseSequence(data.sequence_html);
        const maxMoves = parseBuffer(data.buffer_html);

        let path = findPath(board, sequence, maxMoves, data.isRow);

        if (!path) {
            console.warn(`[Autosolver] No path found. Restarting stage...`);
            await sleep(500);
            continue;
        }

        console.log(`[Autosolver] Path found (${path.length} moves). Executing...`);

        let stageSuccess = false;
        let token = data.token;

        for (let i = 0; i < path.length; i++) {
            await sleep(150 + Math.floor(Math.random() * 100)); 
            
            data = await apiCall('move', { cell_id: path[i], token });
            token = data.token; 
            
            if (data.status === 'fail') {
                console.warn("[Autosolver] Move rejected. Restarting stage...");
                break;
            }
            if (data.ignored) continue; 
            
            if (data.status === 'stage_clear') {
                console.log(`[Autosolver] Stage ${currentStage} cleared.`);
                currentStage = data.next_stage || currentStage + 1; 
                stageSuccess = true;
                await sleep(600); 
                break; 
            }
            
            if (data.status === 'win') {
                console.log(`[Autosolver] Process completed.`);
                
                const rawFlag = data.flag; 
                console.log(`[Autosolver] Flag: ${rawFlag}`);
                
                const overlay = document.getElementById('overlay');
                if(overlay) {
                    overlay.classList.remove('hidden');
                    
                    const flagContainer = document.getElementById('flag-container');
                    if(flagContainer) flagContainer.classList.remove('hidden');
                    
                    const startBtn = document.getElementById('start-btn');
                    if(startBtn) startBtn.classList.add('hidden');
                    
                    const title = document.getElementById('title');
                    if(title) title.innerText = "SUCCESS";
                    
                    const flagOutput = document.getElementById('flag-output');
                    if(flagOutput) {
                        flagOutput.innerText = rawFlag;
                    }
                }
                return;
            }
        }
        
        if (!stageSuccess && data.status !== 'win') {
            await sleep(500);
        }
    }
})();
```
After running this script, the window with flag `BtSCTF{8~5e)py9je%jl.ex%gx}68}` pops up.

### b) Git gud
With quick hand and fast thinking (and/or more attempts) it is possible to beat the game and get the flag without any scripts.

## 3. XOR
When we have a flag and a key, the only step left is to xor them. It can be done for example using Cyberchef.

https://gchq.github.io/CyberChef/#recipe=XOR(%7B'option':'Hex','string':'bl4ckw4ll'%7D,'Standard',false)&input=OH41ZSlweTlqZSVqbC5leCVneH02OA

Final flag: `BtSCTF{321netrunningbasics123}`
