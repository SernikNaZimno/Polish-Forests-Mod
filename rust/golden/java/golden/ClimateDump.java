package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.file.Path;

import pl.polishforests.climate.PolandClimate;
import pl.polishforests.worldgen.chunk.VerticalScale;
import pl.polishforests.worldgen.feature.tatra.WaterPlan;

/** The "climate" section of {@link GoldenDump}: {@link PolandClimate#temperature} at hashed points of both scales. */
final class ClimateDump {
	private ClimateDump() {
	}

	static void dump(Path file) throws IOException {
		float[] bases = {0.685F, 0.7F, 0.8F, 0.75F, 0.6F, 0.95F};
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# gameplay(1)/real(0) base(bits) x y z: temperature(bits) noise");
			for (int i = 0; i < 4000; i++) {
				boolean gameplay = i % 2 == 0;
				VerticalScale scale = gameplay ? VerticalScale.GAMEPLAY : VerticalScale.REAL;
				float base = bases[i % bases.length];
				int x = (int) (WaterPlan.unit(0xC11A, i, 1) * 200_000) - 100_000;
				int z = (int) (WaterPlan.unit(0xC11A, i, 2) * 200_000) - 100_000;
				int y = scale.minY() + (int) (WaterPlan.unit(0xC11A, i, 3) * scale.height());
				w.println((gameplay ? 1 : 0) + " " + Float.floatToRawIntBits(base) + " " + x + " " + y + " " + z + ": "
						+ Float.floatToRawIntBits(PolandClimate.temperature(base, scale, x, y, z)) + " "
						+ Double.doubleToRawLongBits(PolandClimate.noise(x, z)));
			}
		}
	}
}
