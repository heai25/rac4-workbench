package rac4pal;

import ghidra.app.services.AbstractAnalyzer;
import ghidra.app.services.AnalyzerType;
import ghidra.app.util.importer.MessageLog;
import ghidra.framework.options.Options;
import ghidra.program.model.address.AddressSetView;
import ghidra.program.model.listing.Program;
import ghidra.util.exception.CancelledException;
import ghidra.util.task.TaskMonitor;

/**
 * Placeholder anchor analyzer for the Rac4PalAnalyzer extension; the real
 * work happens in the rac4pal.pass.* multi-pass analyzers.
 */
public class Rac4PalAnalyzer extends AbstractAnalyzer {

	public Rac4PalAnalyzer() {
		super("RAC4 PAL Analyzer",
			"PS2/Insomniac analysis passes for Ratchet: Gladiator (SCES_532.85)",
			AnalyzerType.BYTE_ANALYZER);
	}

	@Override
	public boolean getDefaultEnablement(Program program) {
		return true;
	}

	@Override
	public boolean canAnalyze(Program program) {
		return true;
	}

	@Override
	public void registerOptions(Options options, Program program) {
	}

	@Override
	public boolean added(Program program, AddressSetView set, TaskMonitor monitor,
			MessageLog log) throws CancelledException {
		return true;
	}
}