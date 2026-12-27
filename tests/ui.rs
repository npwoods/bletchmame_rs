mod ui {
	slint::include_modules!();
}

#[path = "../src/util.rs"]
mod util;

use std::process::ExitCode;

use slint::StandardListViewItem;
use uiprobe::prelude::*;
use util::IteratorExt;

use ui::AboutDialog;
use ui::AppWindow;
use ui::AuditAsset;
use ui::CheatsDialog;
use ui::CheatsDialogEntry;
use ui::ConfigureDialog;
use ui::ConnectToSocketDialog;
use ui::DeviceAndImageEntry;
use ui::DevicesAndImagesDialog;
use ui::DevicesAndImagesState;
use ui::ImageArchiveDialog;
use ui::ImportMameIniDialog;
use ui::ImportMameIniDialogEntry;
use ui::InfoDisplay;
use ui::InputDialog;
use ui::InputDialogCategory;
use ui::InputDialogEntry;
use ui::InputSelectMultipleDialog;
use ui::InputXyDialog;
use ui::MessageBoxDialog;
use ui::NameCollectionDialog;
use ui::PathsDialog;
use ui::PathsListViewItem;
use ui::SeqPollDialog;
use ui::SoftwareMachine;
use ui::StopWarningDialog;
use ui::SwitchesDialog;
use ui::SwitchesDialogEntry;
use ui::VideoConfigInfo;
use ui::VideoDialog;
use ui::VideoSettings;

fn main() -> ExitCode {
	let mut harness = Harness::new().sizes([(1024, 700), (640, 480)]);

	// AppWindow startup
	harness = harness.scenario("startup", |ctx| {
		let app = ctx.launch(AppWindow::new)?;
		assert_eq!(app.component::<AppWindow>().unwrap().get_apptitle(), "BletchMAME");
		assert_eq!(ctx.view(&app).labels(), ["&File", "&Options", "&Settings", "&Help"]);
		ctx.sweep_at_sizes(&app, "startup");
		ctx.shutdown(app);
		Ok(())
	});

	// AppWindow menus
	for (state, menu) in [
		("file menu", "&File"),
		("options menu", "&Options"),
		("settings menu", "&Settings"),
		("help menu", "&Help"),
	] {
		harness = harness.scenario(state, move |ctx| {
			let app = ctx.launch(AppWindow::new)?;
			ctx.view(&app).click(menu)?;
			ctx.sweep(&app, state);
			ctx.shutdown(app);
			Ok(())
		});
	}

	// AboutDialog
	harness = harness.scenario("about dialog", |ctx| {
		// the wordmark requires a wider window than the narrowest sweep size
		let dialog = ctx.launch(AboutDialog::new)?;
		dialog.component::<AboutDialog>().unwrap().set_version("3.0.0".into());
		ctx.resize(&dialog, 800, 500);
		ctx.sweep(&dialog, "about dialog");
		ctx.shutdown(dialog);
		Ok(())
	});

	// MessageBoxDialog
	harness = harness.scenario("message box dialog", |ctx| {
		sweep_dialog(ctx, "message box dialog", || {
			let dialog = MessageBoxDialog::new()?;
			dialog.set_title_text("Warning".into());
			dialog.set_message_text("The specified ROMs could not be found".into());
			dialog.set_button_texts(["Yes", "No"].into_iter().map(Into::into).collect_model_rc());
			Ok(dialog)
		})
	});

	// NameCollectionDialog
	harness = harness.scenario("name collection dialog", |ctx| {
		sweep_dialog(ctx, "name collection dialog", || {
			let dialog = NameCollectionDialog::new()?;
			dialog.set_title_text("New Collection".into());
			dialog.invoke_set_text("Favorites".into());
			dialog.set_ok_enabled(true);
			Ok(dialog)
		})
	});

	// StopWarningDialog
	harness = harness.scenario("stop warning dialog", |ctx| {
		sweep_dialog(ctx, "stop warning dialog", || {
			let dialog = StopWarningDialog::new()?;
			dialog.set_show_warning_checked(true);
			Ok(dialog)
		})
	});

	// ConnectToSocketDialog
	harness = harness.scenario("connect to socket dialog", |ctx| {
		sweep_dialog(ctx, "connect to socket dialog", || {
			let dialog = ConnectToSocketDialog::new()?;
			dialog.set_host_text("localhost".into());
			dialog.set_port_text("12345".into());
			dialog.set_can_accept(true);
			Ok(dialog)
		})
	});

	// ImageArchiveDialog
	harness = harness.scenario("image archive dialog", |ctx| {
		sweep_dialog(ctx, "image archive dialog", || {
			let dialog = ImageArchiveDialog::new()?;
			dialog.set_image_filename("coco.zip".into());
			dialog.set_list_model(
				["zonx.rom", "rbwd1086.rom"]
					.into_iter()
					.map(StandardListViewItem::from)
					.collect_model_rc(),
			);
			Ok(dialog)
		})
	});

	// DevicesAndImagesDialog
	harness = harness.scenario("devices and images dialog", |ctx| {
		let dialog = ctx.launch(DevicesAndImagesDialog::new)?;
		let state = DevicesAndImagesState {
			entries: [
				DeviceAndImageEntry {
					indent: 0,
					display_tag: "fdc".into(),
					option_names: ["wd17xx", "None"].into_iter().map(Into::into).collect_model_rc(),
					option_descriptions: ["WD1770", "None"].into_iter().map(Into::into).collect_model_rc(),
					current_option_index: 0,
					filename: "".into(),
				},
				DeviceAndImageEntry {
					indent: 1,
					display_tag: "floppydisk1".into(),
					option_names: [""].into_iter().map(Into::into).collect_model_rc(),
					option_descriptions: [""].into_iter().map(Into::into).collect_model_rc(),
					current_option_index: 0,
					filename: "coco_flop.zip:zonx.dsk".into(),
				},
			]
			.into_iter()
			.collect_model_rc(),
			none_string: "None".into(),
		};
		let dev_images = dialog.component::<DevicesAndImagesDialog>().unwrap();
		dev_images.set_state(state);
		dev_images.set_config_dirty(false);
		ctx.sweep_at_sizes(&dialog, "devices and images dialog");
		dev_images.set_config_dirty(true);
		ctx.sweep_at_sizes(&dialog, "devices and images dialog dirty");
		ctx.shutdown(dialog);
		Ok(())
	});

	// ConfigureDialog with machine
	harness = harness.scenario("configure dialog", |ctx| {
		let dialog = ctx.launch(ConfigureDialog::new)?;
		let configure = dialog.component::<ConfigureDialog>().unwrap();
		configure.set_dialog_title("Coco 2B".into());
		configure.set_info(InfoDisplay {
			name: "Color Computer 2B".into(),
			source_file: "coco2b".into(),
			description: "Tandy Color Computer 2B".into(),
			year: "1985".into(),
			provider: "Tandy".into(),
			status: "good".into(),
		});
		configure.set_dev_images_state(DevicesAndImagesState {
			entries: [].into_iter().collect_model_rc(),
			none_string: "None".into(),
		});
		configure.set_bios_selection_model(["Default", "Custom"].into_iter().map(Into::into).collect_model_rc());
		configure.set_bios_selection_index(0);
		configure.set_audit_assets(
			[AuditAsset {
				icon: Default::default(),
				overlay: Default::default(),
				name: "bas13.rom".into(),
				size: "8 KiB".into(),
				audit_messages: ["Good"].into_iter().map(Into::into).collect_model_rc(),
				browse_action: "browse".into(),
			}]
			.into_iter()
			.collect_model_rc(),
		);
		configure.set_video_config_info(VideoConfigInfo {
			video_option_descriptions: ["Default", "Alternative"]
				.into_iter()
				.map(Into::into)
				.collect_model_rc(),
		});
		configure.set_video_use_default_settings(true);
		configure.set_video_settings(VideoSettings {
			video_option_index: 0,
			prescale: 2,
			extra_mame_arguments: "-nosound".into(),
		});
		configure.set_video_default_settings(VideoSettings {
			video_option_index: 0,
			prescale: 1,
			extra_mame_arguments: "".into(),
		});
		ctx.sweep_at_sizes(&dialog, "configure dialog");
		for tab in ["Devices", "General", "Audit", "Video"] {
			ctx.view(&dialog).click(tab)?;
			ctx.sweep_at_sizes(&dialog, &format!("configure dialog {tab}"));
		}
		ctx.shutdown(dialog);
		Ok(())
	});

	// ConfigureDialog with software
	harness = harness.scenario("configure software dialog", |ctx| {
		sweep_dialog(ctx, "configure software dialog", || {
			let dialog = ConfigureDialog::new()?;
			dialog.set_dialog_title("Coco Cartridges".into());
			dialog.set_software_machines(
				[
					SoftwareMachine {
						machine_index: 0,
						description: "Coco 2B".into(),
						checked: true,
					},
					SoftwareMachine {
						machine_index: 1,
						description: "Coco 3".into(),
						checked: false,
					},
				]
				.into_iter()
				.collect_model_rc(),
			);
			dialog.set_software_machines_bulk_all_enabled(false);
			dialog.set_software_machines_bulk_none_enabled(true);
			Ok(dialog)
		})
	});

	// ImportMameIniDialog
	harness = harness.scenario("import mame ini dialog", |ctx| {
		sweep_dialog(ctx, "import mame ini dialog", || {
			let dialog = ImportMameIniDialog::new()?;
			dialog.set_entries(
				[ImportMameIniDialogEntry {
					path_type: "Roms".into(),
					path: "C:\\MAME\\roms".into(),
					current_disposition_index: 0,
					dispositions: ["Keep", "Replace"].into_iter().map(Into::into).collect_model_rc(),
				}]
				.into_iter()
				.collect_model_rc(),
			);
			dialog.set_message_text("1 setting can be imported".into());
			dialog.set_ok_enabled(true);
			Ok(dialog)
		})
	});

	// InputDialog
	harness = harness.scenario("input dialog", |ctx| {
		sweep_dialog(ctx, "input dialog", || {
			let dialog = InputDialog::new()?;
			dialog.set_dialog_title("Input".into());
			dialog.set_categories(
				[InputDialogCategory {
					name: "Joystick".into(),
					entries: [InputDialogEntry {
						name: "Left".into(),
						text: "Key A".into(),
						primary_action: "set-left".into(),
					}]
					.into_iter()
					.collect_model_rc(),
					option_names: ["Analog", "Digital"].into_iter().map(Into::into).collect_model_rc(),
					option_actions: ["analog", "digital"].into_iter().map(Into::into).collect_model_rc(),
					current_option_index: 0,
				}]
				.into_iter()
				.collect_model_rc(),
			);
			dialog.set_restore_defaults_action("restore".into());
			Ok(dialog)
		})
	});

	// InputXyDialog
	harness = harness.scenario("input xy dialog", |ctx| {
		sweep_dialog(ctx, "input xy dialog", || {
			let dialog = InputXyDialog::new()?;
			dialog.set_dialog_title("Joystick".into());
			let entry = |name: &str| InputDialogEntry {
				name: name.into(),
				text: "Key A".into(),
				primary_action: "set".into(),
			};
			dialog.set_left_entry(entry("Left"));
			dialog.set_right_entry(entry("Right"));
			dialog.set_up_entry(entry("Up"));
			dialog.set_down_entry(entry("Down"));
			dialog.set_clear_action("clear".into());
			dialog.set_restore_defaults_action("restore".into());
			Ok(dialog)
		})
	});

	// InputSelectMultipleDialog
	harness = harness.scenario("input select multiple dialog", |ctx| {
		sweep_dialog(ctx, "input select multiple dialog", || {
			let dialog = InputSelectMultipleDialog::new()?;
			dialog.set_entries(["Key A", "Key B"].into_iter().map(Into::into).collect_model_rc());
			Ok(dialog)
		})
	});

	// SeqPollDialog
	harness = harness.scenario("seq poll dialog", |ctx| {
		sweep_dialog(ctx, "seq poll dialog", || {
			let dialog = SeqPollDialog::new()?;
			dialog.set_dialog_title("Input".into());
			dialog.set_dialog_caption("Press a key or button".into());
			dialog.set_mouse_input_titles(
				["Left Button", "Right Button"]
					.into_iter()
					.map(Into::into)
					.collect_model_rc(),
			);
			Ok(dialog)
		})
	});

	// SwitchesDialog
	harness = harness.scenario("switches dialog", |ctx| {
		sweep_dialog(ctx, "switches dialog", || {
			let dialog = SwitchesDialog::new()?;
			dialog.set_dialog_title("DIP Switches".into());
			dialog.set_entries(
				[SwitchesDialogEntry {
					name: "Difficulty".into(),
					options: ["Easy", "Hard"].into_iter().map(Into::into).collect_model_rc(),
					current_option_index: 0,
				}]
				.into_iter()
				.collect_model_rc(),
			);
			dialog.set_restore_defaults_action("restore".into());
			Ok(dialog)
		})
	});

	// CheatsDialog
	harness = harness.scenario("cheats dialog", |ctx| {
		sweep_dialog(ctx, "cheats dialog", || {
			let dialog = CheatsDialog::new()?;
			let entry = |cheat_type: &str, description: &str| CheatsDialogEntry {
				cheat_type: cheat_type.into(),
				cheat_enabled: true,
				description: description.into(),
				comment: "A cheat comment".into(),
				has_changed_script: true,
				value: 5,
				minimum: 0,
				maximum: 10,
				step: 1,
				items: ["Low", "Medium", "High"].into_iter().map(Into::into).collect_model_rc(),
			};
			dialog.set_entries(
				[
					entry("text", "Infinite Lives"),
					entry("one-shot", "Add Credit"),
					entry("on-off", "Invincibility"),
					entry("one-shot-parameter", "Select Level"),
					entry("value-parameter", "Lives"),
					entry("item-list-parameter", "Difficulty"),
				]
				.into_iter()
				.collect_model_rc(),
			);
			Ok(dialog)
		})
	});

	// VideoDialog
	harness = harness.scenario("video dialog", |ctx| {
		sweep_dialog(ctx, "video dialog", || {
			let dialog = VideoDialog::new()?;
			dialog.set_config_info(VideoConfigInfo {
				video_option_descriptions: ["Default", "Alternative"]
					.into_iter()
					.map(Into::into)
					.collect_model_rc(),
			});
			let settings = VideoSettings {
				video_option_index: 0,
				prescale: 2,
				extra_mame_arguments: "-nosound".into(),
			};
			dialog.set_settings(settings.clone());
			dialog.set_original_settings(settings);
			dialog.set_default_settings(VideoSettings {
				video_option_index: 0,
				prescale: 1,
				extra_mame_arguments: "".into(),
			});
			Ok(dialog)
		})
	});

	// PathsDialog
	harness = harness.scenario("paths dialog", |ctx| {
		let dialog = ctx.launch(PathsDialog::new)?;
		let paths = dialog.component::<PathsDialog>().unwrap();
		assert_eq!(dialog.name(), "PathsDialog");
		paths.set_path_labels(["Roms", "Samples"].into_iter().map(Into::into).collect_model_rc());
		paths.set_path_entries(
			[
				PathsListViewItem {
					text: "C:\\MAME\\roms".into(),
					is_error: false,
				},
				PathsListViewItem {
					text: "".into(),
					is_error: false,
				},
			]
			.into_iter()
			.collect_model_rc(),
		);
		paths.set_ok_enabled(true);
		assert_eq!(
			ctx.view(&dialog).labels(),
			[
				"Show Paths For:",
				"Paths:",
				"C:\\MAME\\roms",
				"<          >",
				"OK",
				"Cancel",
				"Browse",
				"Insert",
				"Delete",
			]
		);
		ctx.sweep_at_sizes(&dialog, "paths dialog");
		ctx.view(&dialog).click("Cancel")?;
		ctx.shutdown(dialog);
		Ok(())
	});

	harness.run()
}

fn sweep_dialog<C, F>(ctx: &mut Ctx<'_>, name: &str, setup: F) -> Result<(), Finding>
where
	C: slint::ComponentHandle + 'static,
	F: FnOnce() -> Result<C, slint::PlatformError>,
{
	let dialog = ctx.launch(setup)?;
	ctx.sweep_at_sizes(&dialog, name);
	ctx.shutdown(dialog);
	Ok(())
}
