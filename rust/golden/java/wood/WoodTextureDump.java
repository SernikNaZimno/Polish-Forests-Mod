package wood;

import java.io.PrintWriter;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import pl.polishforests.block.PlanksTexture;
import pl.polishforests.block.WoodPartTexture;

/**
 * Golden values of the wood part textures (decision D-RH4 of docs/rust-horizon/00-plan.md) for the Rust port in
 * rust/crates/pf-content/src/wood.rs: deterministic synthetic ARGB images (no Minecraft texture) through the mod's own
 * {@link WoodPartTexture} for every part and wood set, plus sweeps of the pixel functions. The wood set table is read
 * from WoodSet.java's source (the class needs Minecraft and Fabric to load). Run by rust/golden/regen-wood.sh.
 *
 * <p>Usage: {@code java wood.WoodTextureDump <WoodSet.java> <out dir>}; writes {@code <out>/wood_parts.txt}.
 */
public final class WoodTextureDump {
	private WoodTextureDump() {
	}

	/** A wood set of WoodSet.java: enum name, prefix, planks base, palette. */
	record WoodSetRow(String name, String prefix, String planksBase, int[] palette) {
		String partsBase() {
			return planksBase.substring(0, planksBase.length() - "_planks".length());
		}
	}

	/** The enum constants of WoodSet.java (comments removed first). */
	static List<WoodSetRow> parseSets(String src) {
		String code = src.replaceAll("(?s)/\\*.*?\\*/", " ").replaceAll("//[^\\n]*", "");
		Pattern p = Pattern.compile("(?s)\\n\\s*([A-Z_][A-Z0-9_]*)\\(\"([a-z0-9_]+)\",[^;]*?\"([a-z0-9_]+_planks)\",\\s*new int\\[\\]\\s*\\{([^}]*)\\}");
		Matcher m = p.matcher(code);
		List<WoodSetRow> out = new ArrayList<>();
		while (m.find()) {
			String[] values = m.group(4).split(",");
			List<Integer> palette = new ArrayList<>();
			for (String v : values) {
				String t = v.trim();
				if (!t.isEmpty()) {
					palette.add(Integer.parseInt(t.substring(2), 16));
				}
			}
			out.add(new WoodSetRow(m.group(1), m.group(2), m.group(3), palette.stream().mapToInt(Integer::intValue).toArray()));
		}
		if (out.isEmpty()) {
			throw new IllegalStateException("no wood sets in WoodSet.java");
		}
		return out;
	}

	/** SplitMix64 seeded from a name (FNV-1a over UTF-8, then the finalizer), as the Rust test does. */
	static final class Gen {
		private long state;

		Gen(String name) {
			long h = 0xcbf29ce484222325L;
			for (byte b : name.getBytes(StandardCharsets.UTF_8)) {
				h ^= b & 0xff;
				h *= 0x100000001b3L;
			}
			state = mix(h);
		}

		static long mix(long z) {
			z = (z ^ (z >>> 30)) * 0xbf58476d1ce4e5b9L;
			z = (z ^ (z >>> 27)) * 0x94d049bb133111ebL;
			return z ^ (z >>> 31);
		}

		long next() {
			state += 0x9e3779b97f4a7c15L;
			return mix(state);
		}

		int nextInt(int bound) {
			return (int) Math.floorMod(next() >>> 1, (long) bound);
		}

		/** A brown of random brightness (red dominant: hue about 0–60 degrees, various saturations). */
		int brown() {
			int v = nextInt(256);
			int g = v * (45 + nextInt(50)) / 100;
			int b = v * (15 + nextInt(60)) / 100;
			return (v << 16) | (g << 8) | b;
		}

		/** A pixel of a part: transparent, any alpha, gray, blue, any color, mostly brown wood. */
		int pixel() {
			int k = nextInt(20);
			switch (k) {
				case 0:
					return 0;
				case 1:
					return (nextInt(256) << 24) | brown();
				case 2: {
					int v = nextInt(256);
					return 0xff000000 | (v << 16) | (v << 8) | v;
				}
				case 3: {
					int r = nextInt(100);
					int g = nextInt(140);
					int b = 120 + nextInt(136);
					return 0xff000000 | (r << 16) | (g << 8) | b;
				}
				case 4:
					return 0xff000000 | nextInt(1 << 24);
				default:
					return 0xff000000 | brown();
			}
		}
	}

	/** The synthetic size of a part's base texture. */
	static int[] size(WoodPartTexture.Part part) {
		return switch (part) {
			case SIGN -> new int[] {32, 16};
			case HANGING_SIGN -> new int[] {64, 32};
			case SIGN_SCREEN -> new int[] {24, 26};
			case BOAT -> new int[] {128, 64};
			case CHEST_BOAT -> new int[] {128, 128};
			default -> new int[] {16, 16};
		};
	}

	/** An image: width, height, pixels. */
	record Img(int width, int height, int[] argb) {
	}

	static Img planks(String base) {
		Gen g = new Gen("planks/" + base);
		int w = 16;
		int h = base.equals("spruce") ? 32 : 16;
		int[] px = new int[w * h];
		for (int i = 0; i < px.length; i++) {
			px[i] = g.nextInt(10) == 0 ? g.pixel() : 0xff000000 | g.brown();
		}
		return new Img(w, h, px);
	}

	static String id(WoodPartTexture.Part part) {
		return part.name().toLowerCase(Locale.ROOT);
	}

	/** The synthetic base of a part; a part that shares its wood copies most of the shared base where they overlap. */
	static Img part(String base, WoodPartTexture.Part part, Img shared) {
		Gen g = new Gen(base + "/" + id(part));
		int[] s = size(part);
		int w = s[0];
		int h = s[1];
		int[] px = new int[w * h];
		for (int y = 0; y < h; y++) {
			for (int x = 0; x < w; x++) {
				boolean inside = shared != null && x < shared.width() && y < shared.height();
				if (inside && g.nextInt(4) != 0) {
					px[y * w + x] = shared.argb()[y * shared.width() + x];
				} else {
					px[y * w + x] = g.pixel();
				}
			}
		}
		return new Img(w, h, px);
	}

	static long hash(int[] argb) {
		long h = 0xcbf29ce484222325L;
		for (int p : argb) {
			h ^= p;
			h *= 0x100000001b3L;
		}
		return h;
	}

	static String hex(long h) {
		return String.format("%016x", h);
	}

	static String palette(int[] p) {
		StringBuilder sb = new StringBuilder();
		for (int i = 0; i < p.length; i++) {
			sb.append(i > 0 ? "," : "").append(String.format("%06x", p[i]));
		}
		return sb.toString();
	}

	/** The (set, part) outputs written as full images. */
	static final String[][] FULL = {{"BEECH", "DOOR_TOP"}, {"LARCH", "SIGN_ITEM"}, {"SCOTS_PINE", "HANGING_SIGN_SCREEN"}, {"FIR", "CHEST_BOAT_ITEM"}};

	/** The (lo, hi) planks ranges of the tone sweep. */
	static final double[][] RANGES = {{0, 255}, {0, 0}, {255, 255}, {80, 160}, {37.5, 201.25}, {100, 100}, {10.299, 250.587}, {0, 128},
			{128, 255}, {254.9, 255}, {0.5, 254.5}};

	public static void main(String[] args) throws Exception {
		List<WoodSetRow> sets = parseSets(Files.readString(Path.of(args[0])));
		Path out = Path.of(args[1]);
		Files.createDirectories(out);
		try (PrintWriter w = new PrintWriter(Files.newBufferedWriter(out.resolve("wood_parts.txt"), StandardCharsets.UTF_8))) {
			dump(w, sets);
		}
		System.out.println("wrote " + out.resolve("wood_parts.txt"));
	}

	static void dump(PrintWriter w, List<WoodSetRow> sets) throws Exception {
		w.print("# Golden values of pl.polishforests.block.WoodPartTexture on synthetic images (no Minecraft texture).\n");
		w.print("# Generated by rust/golden/regen-wood.sh (wood.WoodTextureDump); read by rust/crates/pf-content/tests/wood_golden.rs.\n");
		for (WoodSetRow s : sets) {
			w.print("set " + s.name() + " " + s.prefix() + " " + s.planksBase() + " " + s.partsBase() + " " + palette(s.palette()) + "\n");
		}
		for (WoodPartTexture.Part p : WoodPartTexture.Part.values()) {
			WoodPartTexture.Part shared = p.shared();
			w.print("part " + p.name() + " " + p.kind().name() + " " + (shared == null ? "-" : shared.name()) + " " + p.kind().ownFile() + " "
					+ p.path("w") + "\n");
		}
		// Inputs per base wood.
		Map<String, Map<WoodPartTexture.Part, Img>> inputs = new LinkedHashMap<>();
		Map<String, Img> planks = new LinkedHashMap<>();
		for (String base : new String[] {"oak", "spruce"}) {
			Img pl = planks(base);
			planks.put(base, pl);
			w.print("planks " + base + " " + pl.width() + " " + pl.height() + " " + hex(hash(pl.argb())) + "\n");
			Map<WoodPartTexture.Part, Img> parts = new LinkedHashMap<>();
			for (WoodPartTexture.Part p : WoodPartTexture.Part.values()) {
				Img img = part(base, p, p.shared() == null ? null : parts.get(p.shared()));
				parts.put(p, img);
				w.print("input " + base + " " + p.name() + " " + img.width() + " " + img.height() + " " + hex(hash(img.argb())) + "\n");
			}
			inputs.put(base, parts);
		}
		// Every part of every set.
		Map<String, int[]> full = new LinkedHashMap<>();
		for (WoodSetRow s : sets) {
			Img pl = planks.get(s.partsBase());
			for (WoodPartTexture.Part p : WoodPartTexture.Part.values()) {
				Img in = inputs.get(s.partsBase()).get(p);
				int[] o;
				if (p.shared() == null) {
					o = WoodPartTexture.derive(in.argb(), in.width(), in.height(), pl.argb(), pl.width(), pl.height(), s.palette());
				} else {
					Img sh = inputs.get(s.partsBase()).get(p.shared());
					o = WoodPartTexture.deriveShared(in.argb(), in.width(), in.height(), sh.argb(), sh.width(), sh.height(), pl.argb(), pl.width(),
							pl.height(), s.palette());
				}
				w.print("derive " + s.name() + " " + p.name() + " " + in.width() + " " + in.height() + " " + hex(hash(o)) + "\n");
				full.put(s.name() + " " + p.name(), o);
			}
		}
		// All 2^24 colors, opaque, as one 4096 x 4096 part.
		int[] all = new int[1 << 24];
		for (int i = 0; i < all.length; i++) {
			all[i] = 0xff000000 | i;
		}
		for (String[] c : new String[][] {{"BEECH", "oak"}, {"LARCH", "spruce"}}) {
			WoodSetRow s = sets.stream().filter(x -> x.name().equals(c[0])).findFirst().orElseThrow();
			Img pl = planks.get(c[1]);
			int[] o = WoodPartTexture.derive(all, 4096, 4096, pl.argb(), pl.width(), pl.height(), s.palette());
			w.print("allcolors " + s.name() + " " + c[1] + " " + hex(hash(o)) + "\n");
		}
		// Pixel functions: wood flags and luminance bits of every color, tone and ramp sweeps.
		long woodHash = 0xcbf29ce484222325L;
		long lumHash = 0xcbf29ce484222325L;
		for (int i = 0; i < (1 << 24); i++) {
			int c = (i & 0xff) == 0x80 ? i : 0xff000000 | i;
			if ((i & 0xffff) == 0x1234) {
				c = i; // some transparent ones
			}
			woodHash ^= WoodPartTexture.wood(c) ? 1 : 0;
			woodHash *= 0x100000001b3L;
			lumHash ^= Double.doubleToRawLongBits(PlanksTexture.luminance(c));
			lumHash *= 0x100000001b3L;
		}
		w.print("woodflags " + hex(woodHash) + "\n");
		w.print("luminance " + hex(lumHash) + "\n");
		Method tone = WoodPartTexture.class.getDeclaredMethod("tone", double.class, double.class, double.class, int[].class);
		tone.setAccessible(true);
		long toneHash = 0xcbf29ce484222325L;
		long rampHash = 0xcbf29ce484222325L;
		for (WoodSetRow s : sets) {
			for (double[] r : RANGES) {
				for (int k = 0; k <= 1100; k++) {
					double l = k * 0.25 - 5;
					toneHash ^= (int) tone.invoke(null, l, r[0], r[1], s.palette());
					toneHash *= 0x100000001b3L;
				}
			}
			for (int k = -50; k <= 1050; k++) {
				rampHash ^= PlanksTexture.ramp(s.palette(), k / 1000.0);
				rampHash *= 0x100000001b3L;
			}
		}
		w.print("tone " + hex(toneHash) + "\n");
		w.print("ramp " + hex(rampHash) + "\n");
		for (String[] f : FULL) {
			String key = f[0] + " " + f[1];
			int[] o = full.get(key);
			WoodPartTexture.Part p = WoodPartTexture.Part.valueOf(f[1]);
			int[] s = size(p);
			w.print("image " + key + " " + s[0] + " " + s[1] + "\n");
			for (int y = 0; y < s[1]; y++) {
				StringBuilder sb = new StringBuilder();
				for (int x = 0; x < s[0]; x++) {
					sb.append(x > 0 ? " " : "").append(String.format("%08x", o[y * s[0] + x]));
				}
				w.print(sb + "\n");
			}
		}
	}
}
