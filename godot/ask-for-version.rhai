// Get a godot version and set variables for the version as {major}.{minor} and {major}-{minor} (for use with rust feature)

let godot_version = variable::prompt("Godot Version", "4.7", ["4.2", "4.3", "4.4", "4.5", "4.6", "4.7"]);
let godot_feature = `api-${godot_version}`;
godot_feature.replace(".", "-");

debug(`godot_version: ${godot_version}`);
debug(`godot_feature: ${godot_feature}`);

variable::set("godot_version", godot_version);
variable::set("godot_feature", godot_feature);
