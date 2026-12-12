# Aggiunge l'estensione WidgetKit al progetto Xcode generato da `tauri ios init`.
#
# Il progetto iOS è generato e non versionato: le modifiche vanno fatte qui, in
# CI, dopo `tauri ios init` e prima di `tauri ios build`. Lo script usa la gem
# `xcodeproj` (la installa il workflow).
#
# Cosa fa:
#   1. trova il target app (l'unico di tipo application);
#   2. crea il target estensione `CifraWidgets` con i sorgenti Swift;
#   3. collega Info.plist, entitlement App Group e bundle id `<app>.widget`;
#   4. aggiunge l'estensione come dipendenza e la incorpora in PlugIns;
#   5. aggiunge all'app l'ObjC che espone il contenitore condiviso e
#      l'entitlement dello stesso App Group.
require 'xcodeproj'

project_path = ARGV[0]
widgets_dir = File.expand_path(ARGV[1])
group_id = ARGV[2] || 'group.it.cifra.mobile'

abort("progetto mancante: #{project_path}") unless File.exist?(project_path)
abort("sorgenti widget mancanti: #{widgets_dir}") unless File.directory?(widgets_dir)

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

extension = project.new_target(:app_extension, 'CifraWidgets', :ios, '15.0')

swift_file = project.main_group.new_reference(File.join(widgets_dir, 'CifraWidgets.swift'))
extension.add_file_references([swift_file])

extension.build_configurations.each do |config|
  settings = config.build_settings
  settings['PRODUCT_BUNDLE_IDENTIFIER'] = "#{app_bundle_id}.widget"
  settings['PRODUCT_NAME'] = 'CifraWidgets'
  # Percorsi assoluti: il progetto vive in gen/apple e i relativi al repo
  # verrebbero risolti dentro gen/apple.
  settings['INFOPLIST_FILE'] = File.expand_path(File.join(widgets_dir, 'Info.plist'))
  settings['CODE_SIGN_ENTITLEMENTS'] = File.expand_path(File.join(widgets_dir, 'CifraWidgets.entitlements'))
  settings['SWIFT_VERSION'] = '5.0'
  settings['SKIP_INSTALL'] = 'YES'
  settings['APPLICATION_EXTENSION_API_ONLY'] = 'YES'
  settings['TARGETED_DEVICE_FAMILY'] = '1,2'
  settings['GENERATE_INFOPLIST_FILE'] = 'NO'
  settings['CURRENT_PROJECT_VERSION'] = '1'
  settings['MARKETING_VERSION'] = '0.1.0'
end

# L'app dichiara lo stesso App Group e trascina l'ObjC del contenitore.
bootstrap = project.main_group.new_reference(File.join(widgets_dir, 'WidgetBootstrap.m'))
app.add_file_references([bootstrap])
app.build_configurations.each do |config|
  config.build_settings['CODE_SIGN_ENTITLEMENTS'] = File.expand_path(File.join(widgets_dir, 'Cifra.entitlements'))
end

app.add_dependency(extension)

embed = app.copy_files_build_phases.find { |phase| phase.name == 'Embed App Extensions' }
embed ||= app.new_copy_files_build_phase('Embed App Extensions')
embed.symbol_dst_subfolder_spec = :plug_ins
embed.add_file_reference(extension.product_reference)

project.save
puts "Estensione CifraWidgets aggiunta a #{app.name} (#{app_bundle_id}.widget), App Group #{group_id}"
