export type Rect = { x: number; y: number; width: number; height: number };
export type Binding = { connection_id: string; dataset_id: string; field_id: string; row: number; decimals: number | null; prefix: string; suffix: string };
export type ClockSpec = { timezone: string; content: 'time' | 'date' | 'date_time'; hour_cycle: 'twenty_four' | 'twelve'; date_format: 'long' | 'short' | 'iso' | 'weekday' };
export type IconReference = { kind: 'literal'; icon_id: string } | { kind: 'field'; binding: Binding };
export type IconPack = { id: string; name: string; icons: string[]; sizes: number[] };
export type Source = { kind: 'analog_clock'; timezone: string; numerals?: boolean } | { kind: 'qr_code'; binding: Binding; size: number } | { kind: 'icon'; pack_id: string; icon: IconReference; size: number } | { kind: 'literal'; text: string } | { kind: 'field'; binding: Binding } | { kind: 'clock'; clock: ClockSpec };
export function sourceBinding(source: Source): Binding | undefined { return source.kind === 'field' || source.kind === 'qr_code' ? source.binding : source.kind === 'icon' && source.icon.kind === 'field' ? source.icon.binding : undefined; }
export type Block = { id: string; source: Source; font_size: number; font_weight?: 'regular' | 'bold'; align: string; overflow: string; rect?: Rect };
export type Rotation = { interval_secs: number; paused: boolean; paused_member?: string; members: Component[] };
export type Component = { id: string; label?: string; rect: Rect; padding: number; gap: number; border: boolean; inverted?: boolean; content_layout?: 'flow' | 'positioned'; refresh_hint?: 'automatic' | 'partial' | 'full'; min_update_secs?: number; blocks: Block[]; rotation?: Rotation };
export type DisplayPage = { id: string; name: string; dwell_secs: number; components: string[]; window?: {timezone: string; start: string; end: string} };
export type Layout = { pages?: DisplayPage[]; schema_version: number; display: { id: string; width: number; height: number }; components: Component[]; inverted?: boolean };
export type BlockPlacement = { id: string; rect: Rect | null; content_size?: { minimum_width: number; width: number; height: number }; overflow?: boolean };
