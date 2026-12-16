import Testing
@testable import frame_reader

@Test func `CRC check value "123456789".`() {
    let checkInput: [UInt8] = Array("123456789".utf8)
    
    #expect(CRC.crc16CcittFalse(data: checkInput) == 0x29B1)
}

@Test func `A real frame, correctly calculated CRC.`() {
    let realFrameCrcInput: [UInt8] = [0x0A, 0x14, 0x01, 0x01, 0xEF, 0xD6,
                                      0x00, 0x00, 0x5C, 0x08, 0xF4, 0x15]
    
    #expect(CRC.crc16CcittFalse(data: realFrameCrcInput) == 0x5E2E)
}

