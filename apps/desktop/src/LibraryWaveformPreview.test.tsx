import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { LibraryWaveformPreview } from "./LibraryWaveformPreview";

describe("LibraryWaveformPreview", () => {
  it("exposes loading and not-yet-analyzed states", () => {
    const loadingMarkup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Track"
        loading
        peaks={null}
        durationSeconds={null}
        beatgrid={null}
      />,
    );
    const emptyMarkup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Track"
        loading={false}
        peaks={null}
        durationSeconds={null}
        beatgrid={null}
      />,
    );
    const gridWithoutWaveformMarkup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Track"
        loading={false}
        peaks={null}
        durationSeconds={10}
        beatgrid={{ bpm: 120, firstDownbeatMs: 500, draft: true }}
      />,
    );

    expect(loadingMarkup).toContain('role="status"');
    expect(loadingMarkup).toContain("Loading saved waveform");
    expect(emptyMarkup).toContain("No saved waveform");
    expect(gridWithoutWaveformMarkup).toContain("No saved waveform summary");
    expect(gridWithoutWaveformMarkup).toContain('data-draft="true"');
  });

  it("renders an accessible waveform from the normalized saved peaks", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0, 0.5, 1]}
        durationSeconds={null}
        beatgrid={null}
      />,
    );

    expect(markup).toContain('role="img"');
    expect(markup).toContain('aria-label="Saved waveform for Glass Lines"');
    expect(markup.match(/aria-hidden="true"/g)).toHaveLength(3);
    expect(markup).toContain("height:3%");
    expect(markup).toContain("height:50%");
    expect(markup).toContain("height:100%");
  });

  it("renders only user-supplied phrase boundaries over the saved waveform", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0.4, 0.8]}
        durationSeconds={10}
        beatgrid={null}
        phraseSections={[
          { id: 7, kind: "intro", startMs: 0, endMs: 2_500 },
          { id: 8, kind: "drop", startMs: 2_500, endMs: 10_000 },
        ]}
      />,
    );

    expect(markup).toContain(
      'aria-label="Saved waveform for Glass Lines; manual phrase sections: Intro 0:00.000 to 0:02.500, Drop 0:02.500 to 0:10.000"',
    );
    expect(markup).toContain('data-kind="intro"');
    expect(markup).toContain('data-kind="drop"');
    expect(markup).toContain("left:0%;width:25%");
    expect(markup).toContain("left:25%;width:75%");
  });
});
