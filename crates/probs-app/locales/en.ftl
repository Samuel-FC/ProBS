# ProBS English UI text. Keys are looked up by `i18n::t`.
# Syntax: the simple-message subset of Fluent (key = text, placeables { $name }).

## Project and files
untitled = Untitled
edited = Edited
open = Open…
save = Save
recovered-notice = ProBS restored the unsaved changes from your last session. Save them to keep them.
open-failed = Could not open the project: { $error }
save-failed = Could not save the project: { $error }
project-file = ProBS project
unsaved-title = Save changes to “{ $name }”?
unsaved-body = Your changes will be lost if you don’t save them.
dont-save = Don’t Save
cancel = Cancel
ok = OK

## Toolbar
mode-studio = Studio
mode-direct = Direct
mode-inherit = Project
transition-all = TRANSITION ALL
clear-all = Clear All
undo = Undo
redo = Redo

## Screen columns
add-screen = + Screen
screen-default-name = Screen { $n }
screen-settings = Settings
screen-settings-title = Screen: { $name }
linked = Linked
unlinked = Unlinked
linked-hint = Linked screens switch scenes together
placeholder = Placeholder
live = LIVE
preview = PREVIEW
transition = Transition
nothing = Nothing
name = Name
canvas = Canvas
frame-rate = Frame rate
mode = Mode
output = Output
output-placeholder-hint = No output yet: displays, DeckLink and NDI arrive in M2 and M7.
move-left = Move Left
move-right = Move Right
delete-screen = Delete Screen

## Scenes
scenes = SCENES
add-scene = + Scene
scene-default-name = Scene { $n }
rename = Rename…
colour = Colour
move-up = Move Up
move-down = Move Down
exclude-here = Exclude on This Screen
include-here = Include on This Screen
delete-scene = Delete Scene

## Layers
layers = LAYERS
drop-elements-here = Drag elements here
visible = Visible
locked = locked
lock = Lock
unlock = Unlock
bring-forward = Bring Forward
send-backward = Send Backward
copy-layers-to = Copy Layers to Screen
remove-layer = Remove Layer

## Inspector
inspector = Inspector
inspector-empty = Select a layer or an element to see its properties.
transform = Transform
rotation = Rotation
opacity = Opacity
properties = Properties
no-properties = This element has no style properties.
overridden = Overridden on this layer
inherited = Inherited from the element
reset = Reset
reset-hint = Go back to the element’s global value
global-defaults = Global defaults
global-defaults-hint = Changing these updates every layer that does not override them.

## Dock and element library
tab-elements = Elements
tab-lyrics = Lyrics
tab-bible = Bible
tab-media = Media
tab-timers = Timers & Messages
tab-audio = Audio
tab-lyrics-later = Songs and the lyric slide grid arrive in M4.
tab-bible-later = Bible search and verses arrive in M5.
tab-media-later = The media browser arrives in M3.
tab-timers-later = Timers and stage messages arrive in M6.
tab-audio-later = Audio routing arrives in M6.
elements-hint = Drag an element onto a layer stack to place it.
new-element = + New Element
no-elements = No elements yet. Use “+ New Element”.
delete-element = Delete Element
delete-element-hint = Also removes it from every scene
kind-colour = Colour
kind-text = Text
kind-image = Image
kind-video = Video
kind-lyrics-current = Lyrics (current)
kind-lyrics-next = Lyrics (next)
kind-bible-verse = Bible verse
kind-bible-reference = Bible reference
kind-stage-message = Stage message

## API
api-listening = API on port { $port }
api-off = API off
