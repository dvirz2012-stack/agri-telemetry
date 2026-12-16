import Testing
@testable import frame_reader

// docs/frame-spec.md worked example
let workedExample: [UInt8] = [0xAA, 0x55, 0x0A, 0x07, 0x01, 0x00, 0x60, 0xEA, 0x00, 0x00, 0x9B, 0x0A, 0x14, 0x19, 0xB8, 0xEA]

// Real frame captured from the Pico, Dec 10
let realFrame: [UInt8] = [0xAA, 0x55, 0x0A, 0x14, 0x01, 0x01, 0xEF, 0xD6, 0x00, 0x00, 0x5C, 0x08, 0xF4, 0x15, 0x2E, 0x5E]

@Test func `Decoding the worked example correctly.`() throws {
    let res = try decodeFrame(frame: workedExample)
    
    #expect(res.seq == 7)
    #expect(res.reading == Reading(zoneID: 0, uptimeMs: 60000, tempCentiC: 2715, humidityCentiPct: 6420))
}

@Test func `Decoding the real frame correctly.`() throws {
    let res = try decodeFrame(frame: realFrame)
    
    #expect(res.seq == 20)
    #expect(res.reading == Reading(zoneID: 1, uptimeMs: 55023, tempCentiC: 2140, humidityCentiPct: 5620))
}

@Test func `Flipped byte, bad CRC.`() throws {
    var corrupted = workedExample
    corrupted[7] ^= 0x01 // changes only corrupted, flips byte 7, in the payload, which corrupts the data itself.
    
    #expect(throws: DecodeError.badCrc) { try decodeFrame(frame: corrupted) }
}
