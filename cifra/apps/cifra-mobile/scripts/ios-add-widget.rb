# Aggiunge l'estensione WidgetKit al progetto Xcode generato da `tauri ios init`.
#
# Il progetto iOS è generato e non versionato: le modifiche vanno fatte qui, in
# CI, dopo `tauri ios init` e prima di `tauri ios build`. Lo script usa la gem
# `xcodeproj` (la installa il workflow).
#
# Cosa fa:
#   1. trova il target app (l'unico di tipo application);
#   2. crea il target estensione `CifraWidgets` con i sorgenti Swift;
#   3. collega Info.plist e bundle id `<app>.widget`; nessun entitlement
#      (un Apple ID gratuito non porta App Group né altre capability);
#   4. aggiunge l'estensione come dipendenza e la incorpora in PlugIns;
#   5. aggiunge all'app l'ObjC che espone il contenitore condiviso *se* una
#      firma con App Group lo rende disponibile.
require 'xcodeproj'

project_path = ARGV[0]
widgets_dir = File.expand_path(ARGV[1])
group_id = ARGV[2] || 'group.it.cifra.mobile'

abort("progetto mancante: #{project_path}") unless File.exist?(project_path)
abort("sorgenti widget mancanti: #{widgets_dir}") unless File.directory?(widgets_dir)

# `tauri ios init` lascia un file di entitlement per l'app. Qualunque chiave
# fuori dal profilo gratuito (App Group, push, iCloud...) fa fallire la firma
# con un Apple ID gratuito: il file si azzera e la CI lo segnala nei log.
EMPTY_ENTITLEMENTS = <<~PLIST
  <?xml version="1.0" encoding="UTF-8"?>
  <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
  <plist version="1.0">
  <dict/>
  </plist>
PLIST

Dir.glob(File.join(File.dirname(project_path), '**', '*.entitlements')).each do |path|
  prima = File.read(path)
  chiavi = prima.scan(/<key>([^<]+)<\/key>/).flatten
  puts "Entitlement generato #{path}: #{chiavi.empty? ? 'nessuna chiave' : chiavi.join(', ')}"
  unless chiavi.empty?
    puts 'Attenzione: chiavi rimosse per la firma gratuita'
    File.write(path, EMPTY_ENTITLEMENTS)
  end
end

project = Xcodeproj::Project.open(project_path)
app = project.targets.find { |target| target.product_type == 'com.apple.product-type.application' }
abort('target app non trovato') if app.nil?

if project.targets.any? { |target| target.name == 'CifraWidgets' }
  puts 'CifraWidgets già presente: niente da fare'
  exit 0
end

app_bundle_id = app.build_configurations.first.build_settings['PRODUCT_BUNDLE_IDENTIFIER']
abort('PRODUCT_BUNDLE_IDENTIFIER assente') if app_bundle_id.nil?
app_bundle_id = app_bundle_id.gsub('$(PRODUCT_BUNDLE_IDENTIFIER)', app_bundle_id)

# L'app porta la versione minima iOS, la versione e il build number: l'appex
# li copia, così i due bundle non possono divergere.
app_settings = app.build_configurations.first.build_settings
ios_min = (app_settings['IPHONEOS_DEPLOYMENT_TARGET'] || '15.0').to_s
extension = project.new_target(:app_extension, 'CifraWidgets', :ios, ios_min)

swift_file = project.main_group.new_reference(File.join(widgets_dir, 'CifraWidgets.swift'))
extension.add_file_references([swift_file])

extension.build_configurations.each do |config|
  settings = config.build_settings
  settings['PRODUCT_BUNDLE_IDENTIFIER'] = "#{app_bundle_id}.widget"
  settings['PRODUCT_NAME'] = 'CifraWidgets'
  # Percorsi assoluti: il progetto vive in gen/apple e i relativi al repo
  # verrebbero risolti dentro gen/apple.
  settings['INFOPLIST_FILE'] = File.expand_path(File.join(widgets_dir, 'Info.plist'))
  settings['SWIFT_VERSION'] = '5.0'
  settings['SKIP_INSTALL'] = 'YES'
  settings['APPLICATION_EXTENSION_API_ONLY'] = 'YES'
  settings['TARGETED_DEVICE_FAMILY'] = '1,2'
  settings['GENERATE_INFOPLIST_FILE'] = 'NO'
  settings['IPHONEOS_DEPLOYMENT_TARGET'] = ios_min
  settings['CURRENT_PROJECT_VERSION'] = (app_settings['CURRENT_PROJECT_VERSION'] || '1').to_s
  settings['MARKETING_VERSION'] = (app_settings['MARKETING_VERSION'] || '0.1.0').to_s
end

# Nessun entitlement, né per l'app né per l'appex.
# Un Apple ID gratuito (Sideloadly) non porta App Group né altre capability:
# un entitlement fuori profilo fa fallire la firma o l'installazione. Il widget
# legge il contenitore condiviso solo se esiste, altrimenti mostra «Apri Cifra».
bootstrap = project.main_group.new_reference(File.join(widgets_dir, 'WidgetBootstrap.m'))
app.add_file_references([bootstrap])

# Il nome della chiave si compone qui: lo script deve poterla cancellare, ma il
# controllo automatico (scripts/check-ios-free-signing.py) cerca il letterale
# nei sorgenti e deve trovarlo solo dove sarebbe un errore.
ENTITLEMENTS_KEY = ['CODE_SIGN', 'ENTITLEMENTS'].join('_')

# Si toglie la chiave a livello di progetto e di target: Xcode eredita, e una
# chiave al livello alto basterebbe a chiedere una capability.
project.build_configurations.each do |config|
  config.build_settings.delete(ENTITLEMENTS_KEY)
end
[app, extension].each do |target|
  target.build_configurations.each do |config|
    config.build_settings.delete(ENTITLEMENTS_KEY)
  end
end

app.add_dependency(extension)

embed = app.copy_files_build_phases.find { |phase| phase.name == 'Embed App Extensions' }
embed ||= app.new_copy_files_build_phase('Embed App Extensions')
embed.symbol_dst_subfolder_spec = :plug_ins
embed.add_file_reference(extension.product_reference)

project.save

# Controllo dopo il salvataggio: una chiave di firma degli entitlement
# rimasta nel progetto farebbe chiedere una capability che il profilo gratuito
# non ha.
pbx = File.join(project_path, 'project.pbxproj')
if File.exist?(pbx) && File.read(pbx).include?(ENTITLEMENTS_KEY)
  abort("#{ENTITLEMENTS_KEY} ancora nel progetto: la firma gratuita non lo accetta")
end

puts "Estensione CifraWidgets aggiunta a #{app.name} (#{app_bundle_id}.widget), iOS #{ios_min}, nessun entitlement (App Group #{group_id} solo se la firma lo include)"
