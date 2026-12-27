#![cfg_attr(not(test), windows_subsystem = "windows")]
// `uiprobe` is optional behind `ui-harness` and used by tests/ui.rs; referencing it here
// keeps Cargo's `unused_dependencies` lint quiet for non-test builds
#[cfg(feature = "ui-harness")]
use uiprobe as _;
mod action;
mod appstate;
mod appwindow;
mod archive;
mod assethash;
mod audit;
mod backend;
mod channel;
mod chd;
mod collections;
mod debugstr;
mod devimageconfig;
mod dialogs;
mod guiutils;
mod history;
mod history_xml;
mod icon;
mod imagedesc;
mod importmameini;
mod info;
mod infodisplay;
mod interaction_monitor;
mod job;
mod mconfig;
mod models;
mod parse;
mod platform;
mod prefs;
mod runtime;
mod selection;
mod snapview;
mod software;
mod status;
mod threadlocalbubble;
mod util;
mod version;
mod videoconfig;
mod xml;

#[cfg(feature = "diagnostics")]
mod diagnostics;

use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;

use appwindow::AppWindowing;
use clap::Parser;
use dirs::config_local_dir;
use slint::ComponentHandle;
use slint::run_event_loop;
use slint::spawn_local;
use tracing_subscriber::EnvFilter;

use crate::appwindow::AppArgs;
use crate::backend::BackendRuntime;
use crate::backend::SlintBackend;
use crate::platform::platform_init;
use crate::runtime::MameStderr;
use crate::ui::AppWindow;

mod ui {
	slint::include_modules!();
}

#[derive(Parser, Debug)]
#[command(name = "basic")]
struct Opt {
	#[arg(long, value_parser = clap::value_parser!(PathBuf))]
	prefs_path: Option<PathBuf>,

	#[arg(long)]
	mame_windowing: Option<AppWindowing>,

	#[cfg_attr(feature = "slint-qt-backend", arg(long))]
	slint_backend: Option<SlintBackend>,

	#[cfg(target_os = "windows")]
	#[arg(long)]
	echo_interaction_monitor: Option<String>,

	#[arg(long)]
	interaction_monitor: bool,

	#[cfg(feature = "diagnostics")]
	#[arg(long)]
	process_listxml: bool,

	#[cfg(feature = "diagnostics")]
	#[arg(long, value_parser = clap::value_parser!(PathBuf))]
	process_listxml_file: Option<PathBuf>,

	#[cfg_attr(feature = "diagnostics", arg(long))]
	#[cfg_attr(not(feature = "diagnostics"), arg(skip))]
	log: Option<String>,

	#[cfg_attr(feature = "diagnostics", arg(long))]
	#[cfg_attr(not(feature = "diagnostics"), arg(skip))]
	no_capture_mame_stderr: bool,

	#[cfg_attr(feature = "diagnostics", arg(long))]
	#[cfg_attr(not(feature = "diagnostics"), arg(skip))]
	title: Option<String>,

	#[cfg_attr(feature = "diagnostics", arg(long))]
	#[cfg_attr(not(feature = "diagnostics"), arg(skip))]
	prefix_title_with_mode: bool,

	#[cfg(feature = "diagnostics")]
	#[arg(long = "exercise-mame-tests", value_parser = clap::value_parser!(String))]
	exercise_mame_tests: Option<String>,

	#[cfg(feature = "diagnostics")]
	#[arg(last = true)]
	last: Vec<String>,
}

fn main() -> ExitCode {
	// platform-specific stuff
	let _platform_specific = platform_init().unwrap();

	// get the command line arguments
	let opts = Opt::parse();

	// set up logging
	let log = opts.log.or_else(|| std::env::var("RUST_ENV").ok());
	if let Some(log) = log {
		tracing_subscriber::fmt().with_env_filter(EnvFilter::new(log)).init();
	}

	// are we doing diagnostics
	#[cfg(feature = "diagnostics")]
	{
		use crate::diagnostics::exercise_mame_tests;
		use crate::diagnostics::info_db_from_xml_file;

		let process_listxml = match (opts.process_listxml, opts.process_listxml_file.as_deref()) {
			(false, None) => None,
			(true, None) => Some(None),
			(false, Some(path)) => Some(Some(path)),
			(true, Some(_)) => panic!("Cannot specify --process-listxml and --process-listxml-file simultaneously"),
		};

		if let Some(path) = process_listxml {
			return info_db_from_xml_file(path);
		}

		if let Some(path) = opts.exercise_mame_tests.as_deref() {
			return exercise_mame_tests(path, &opts.last);
		}
	}

	// echo console?
	#[cfg(target_os = "windows")]
	if let Some(pipe_name) = opts.echo_interaction_monitor.as_deref() {
		return if crate::platform::win_echo_interaction_monitor_main(pipe_name).is_ok() {
			ExitCode::SUCCESS
		} else {
			ExitCode::FAILURE
		};
	}

	// identify the preferences directory
	let prefs_path = opts.prefs_path.unwrap_or_else(|| {
		let mut path = config_local_dir().unwrap_or_default();
		path.push("BletchMAME");
		path
	});

	// are we supposed to capture MAME's stderr? we almost always do, except when debugging
	let mame_stderr = if opts.no_capture_mame_stderr {
		MameStderr::Inherit
	} else {
		MameStderr::Capture
	};

	// windowing?
	let mame_windowing = opts.mame_windowing.unwrap_or_default();

	// set up the tokio runtime
	let tokio_runtime = tokio::runtime::Builder::new_multi_thread()
		.enable_time()
		.build()
		.unwrap();
	let _guard = tokio_runtime.enter();

	// set up the Slint back end
	let backend_type = opts.slint_backend.unwrap_or_default();
	let backend_runtime = BackendRuntime::new(backend_type).expect("slint backend setup failed");

	// run the application window...
	let args = AppArgs {
		prefs_path,
		mame_stderr,
		mame_windowing,
		backend_runtime,
		interaction_monitor: opts.interaction_monitor,
	};
	let app_window = AppWindow::new().expect("Failed to create main window");
	if let Some(title) = opts.title {
		app_window.set_apptitle(title.into());
	}
	app_window.set_prefix_title_with_mode(opts.prefix_title_with_mode);
	let app_window = Rc::new(app_window);
	let app_window_clone = app_window.clone();
	let fut = async move {
		appwindow::start(&app_window_clone, args).await;
	};
	spawn_local(fut).unwrap();

	// ...and run run run!
	run_event_loop().unwrap();
	let _ = app_window.hide();
	ExitCode::SUCCESS
}

#[cfg(test)]
mod test {
	use std::assert_matches;

	use clap::Parser;

	use super::Opt;

	#[test]
	fn opts_from_args() {
		let empty_args = vec!["bletchmame"];
		let attrs = Opt::try_parse_from(empty_args);
		assert_matches!(attrs, Ok(_));
	}
}
