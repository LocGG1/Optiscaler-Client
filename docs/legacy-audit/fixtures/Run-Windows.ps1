param(
    [ValidateSet('all', 'install', 'library')]
    [string] $Suite = 'all',
    [ValidateRange(1, 5)]
    [int] $Repeat = 2
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($env:OS -ne 'Windows_NT') { throw 'This fixture requires Windows.' }

$legacyRepo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../../..')).Path
$legacyRelease = Join-Path $legacyRepo 'bin/Release/net10.0/win-x64'
$legacyAssembly = Get-Item -LiteralPath (Join-Path $legacyRelease 'OptiscalerClient.dll')
$legacyVersion = $legacyAssembly.VersionInfo.ProductVersion
if ($legacyVersion -ne '1.0.8+f24058f6d0ad7dc9cf88d5fec426a8f8c98fc20f') {
    throw 'Build the Windows x64 Release assembly from the audited revision first.'
}
$fixtureDotnet = (Get-Command dotnet.exe -CommandType Application).Source
$fixtureTempParent = [System.IO.Path]::GetFullPath([System.IO.Path]::GetTempPath())
$fixtureRun = Join-Path $fixtureTempParent ('OptiScaler-legacy-' + [Guid]::NewGuid().ToString('N'))
$fixtureWatch = [System.Diagnostics.Stopwatch]::StartNew()
New-Item -ItemType Directory -Path $fixtureRun | Out-Null

function Invoke-FixtureDotnet([string] $Arguments, [string] $WorkingDirectory, [hashtable] $Variables) {
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $fixtureDotnet
    $start.Arguments = $Arguments
    $start.WorkingDirectory = $WorkingDirectory
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    foreach ($variable in $Variables.GetEnumerator()) {
        $start.EnvironmentVariables[$variable.Key] = $variable.Value
    }
    $child = [System.Diagnostics.Process]::Start($start)
    try {
        $output = $child.StandardOutput.ReadToEndAsync()
        $errors = $child.StandardError.ReadToEndAsync()
        if (-not $child.WaitForExit(90000)) {
            $child.Kill()
            $child.WaitForExit()
            throw 'Fixture process timed out.'
        }
        foreach ($stream in @($output, $errors)) {
            $message = $stream.GetAwaiter().GetResult().Replace($fixtureRun, '<fixture>')
            if ($message.Trim()) { Write-Host $message.TrimEnd() }
        }
        if ($child.ExitCode -ne 0) { throw "Fixture process exited with code $($child.ExitCode)." }
    }
    finally {
        $child.Dispose()
    }
}

try {
    $fixtureBuild = Join-Path $fixtureRun 'build'
    $fixturePayload = Join-Path $fixtureBuild 'payload'
    $fixtureSdk = Join-Path $fixtureRun 'sdk'
    New-Item -ItemType Directory -Path $fixtureBuild, $fixturePayload, $fixtureSdk | Out-Null
    $fixtureNames = @('OptiscalerClient.dll', 'Avalonia*.dll', 'SharpCompress.dll', 'System.Management.dll',
        'ValveKeyValue.dll', 'YamlDotNet.dll', 'MicroCom.Runtime.dll', 'SkiaSharp.dll', 'HarfBuzzSharp.dll',
        'av_libglesv2.dll', 'libHarfBuzzSharp.dll', 'libSkiaSharp.dll', 'Tmds.DBus.Protocol.dll')
    foreach ($name in $fixtureNames) {
        Get-ChildItem -LiteralPath $legacyRelease -Filter $name -File | Copy-Item -Destination $fixturePayload
    }
    $fixtureHash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $fixturePayload 'OptiscalerClient.dll')).Hash
    Write-Host "Legacy: $legacyVersion SHA-256 $fixtureHash"
    foreach ($source in Get-ChildItem -LiteralPath $PSScriptRoot -Filter '*.cs.txt' -File) {
        Copy-Item -LiteralPath $source.FullName -Destination (Join-Path $fixtureBuild $source.BaseName)
    }
    @'
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0-windows</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
    <UseAppHost>false</UseAppHost>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <Reference Include="payload/OptiscalerClient.dll;payload/Avalonia*.dll;payload/SharpCompress.dll;payload/System.Management.dll;payload/ValveKeyValue.dll;payload/YamlDotNet.dll;payload/MicroCom.Runtime.dll;payload/SkiaSharp.dll;payload/HarfBuzzSharp.dll;payload/Tmds.DBus.Protocol.dll" />
    <None Include="payload/av_libglesv2.dll;payload/libHarfBuzzSharp.dll;payload/libSkiaSharp.dll" Link="%(Filename)%(Extension)" CopyToOutputDirectory="PreserveNewest" />
  </ItemGroup>
</Project>
'@ | Set-Content -LiteralPath (Join-Path $fixtureBuild 'LegacyFixture.csproj') -Encoding UTF8
    '<configuration><packageSources><clear /></packageSources></configuration>' |
        Set-Content -LiteralPath (Join-Path $fixtureBuild 'NuGet.Config') -Encoding UTF8

    $sdkEnv = @{
        TEMP = $fixtureSdk
        TMP = $fixtureSdk
        DOTNET_CLI_HOME = $fixtureSdk
        DOTNET_ADD_GLOBAL_TOOLS_TO_PATH = '0'
        DOTNET_CLI_TELEMETRY_OPTOUT = '1'
        DOTNET_NOLOGO = '1'
        NUGET_PACKAGES = (Join-Path $fixtureSdk 'packages')
    }
    Invoke-FixtureDotnet 'build -c Release --disable-build-servers -v minimal' $fixtureBuild $sdkEnv
    $fixtureAssembly = Join-Path $fixtureBuild 'bin/Release/net10.0-windows/LegacyFixture.dll'
    $modes = if ($Suite -eq 'all') { @('install', 'library') } else { @($Suite) }
    for ($run = 1; $run -le $Repeat; $run++) {
        foreach ($mode in $modes) {
            $caseRoot = Join-Path $fixtureRun "$mode-$run"
            $caseTemp = Join-Path $caseRoot 'temp'
            $caseProfile = Join-Path $caseRoot 'profile'
            New-Item -ItemType Directory -Path $caseRoot, $caseTemp, $caseProfile | Out-Null
            New-Item -ItemType File -Path (Join-Path $caseRoot '.legacy-fixture') | Out-Null
            $caseEnv = $sdkEnv.Clone()
            $caseEnv['OPTISCALER_CLIENT_APPDATA'] = $caseProfile
            $caseEnv['LEGACY_FIXTURE_ROOT'] = $caseRoot
            $caseEnv['TEMP'] = $caseTemp
            $caseEnv['TMP'] = $caseTemp
            Write-Host "Run $run/$Repeat ($mode)"
            Invoke-FixtureDotnet ('"{0}" {1}' -f $fixtureAssembly, $mode) $caseRoot $caseEnv
        }
    }
    Write-Host ('Total: {0:F3}s' -f $fixtureWatch.Elapsed.TotalSeconds)
}
finally {
    $resolved = (Resolve-Path -LiteralPath $fixtureRun).Path
    if ([System.IO.Path]::GetDirectoryName($resolved) -eq [System.IO.Path]::GetDirectoryName($fixtureRun) -and
        [System.IO.Path]::GetFileName($resolved) -match '^OptiScaler-legacy-[0-9a-f]{32}$' -and
        -not ((Get-Item -LiteralPath $resolved).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
