param([string]$Command, [string]$Task)
$ErrorActionPreference = "Stop"
Set-Location ($PSScriptRoot)
$Image = "lithia-ui-tasks"
$Name = "lithia-ui-tasks"
$Url = "http://localhost:6080/vnc.html?autoconnect=1&resize=scale&reconnect=1"

function Start-Desktop {
    docker image inspect $Image *> $null
    if ($LASTEXITCODE -ne 0) { docker build -t $Image . }
    if (-not (docker ps -q -f "name=^$Name$")) {
        docker rm -f $Name *> $null
        docker run -d --name $Name -p 6080:6080 -v "${PWD}:/app" -v lithia-ui-target:/target $Image | Out-Null
    }
    Write-Host "The app window shows up here: $Url"
}

switch ($Command) {
    "build" { docker build -t $Image . }
    "run" {
        if ($Task -notin @("1", "2", "3")) { Write-Host "usage: .\run.ps1 run 1|2|3"; exit 1 }
        Start-Desktop
        docker exec $Name pkill -f /target/debug/b *> $null
        docker exec -it $Name cargo run --bin "b$Task"
    }
    "stop" { docker rm -f $Name }
    "clean" {
        docker rm -f $Name *> $null
        docker volume rm lithia-ui-target *> $null
        docker rmi $Image
    }
    default { Write-Host "usage: .\run.ps1 build | run 1|2|3 | stop | clean" }
}
