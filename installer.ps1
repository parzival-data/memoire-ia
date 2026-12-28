# Installe le programme « memoire » sous Windows, sans rien compiler. La somme de contrôle est vérifiée avant.
$ErrorActionPreference = "Stop"
$version = if ($env:MEMOIRE_VERSION) { $env:MEMOIRE_VERSION } else { "0.10.0" }
$source = if ($env:MEMOIRE_SOURCE) { $env:MEMOIRE_SOURCE } else { "https://github.com/parzival-data/memoire-ia/releases/download/v$version" }
$dossier = if ($env:MEMOIRE_DOSSIER) { $env:MEMOIRE_DOSSIER } else { Join-Path $env:LOCALAPPDATA "Programs\memoire" }
$fichier = "memoire-windows-x86_64.zip"

$travail = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory $travail | Out-Null
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -UseBasicParsing "$source/$fichier" -OutFile "$travail\$fichier"
    Invoke-WebRequest -UseBasicParsing "$source/sommes.txt" -OutFile "$travail\sommes.txt"
    $ligne = Get-Content "$travail\sommes.txt" | Where-Object { $_.EndsWith(" $fichier") }
    $recue = (Get-FileHash "$travail\$fichier" -Algorithm SHA256).Hash
    if (-not $ligne -or $ligne.Split(" ")[0] -ne $recue) { throw "La somme de contrôle de $fichier ne correspond pas : rien n'est installé." }
    New-Item -ItemType Directory -Force $dossier | Out-Null
    Expand-Archive "$travail\$fichier" $dossier -Force
    $chemins = [Environment]::GetEnvironmentVariable("Path", "User")
    if (($chemins -split ";") -notcontains $dossier) {
        [Environment]::SetEnvironmentVariable("Path", "$chemins;$dossier", "User")
    }
    # Le réglage ci-dessus ne vaut que pour les prochaines fenêtres : celle-ci doit aussi trouver le programme.
    if (($env:Path -split ";") -notcontains $dossier) { $env:Path = "$env:Path;$dossier" }
    Write-Output "memoire $version est dans $dossier. Tu peux l'utiliser ici. Ferme puis rouvre les autres terminaux et les applications d'IA déjà ouverts."
} finally {
    Remove-Item -Recurse -Force $travail
}
