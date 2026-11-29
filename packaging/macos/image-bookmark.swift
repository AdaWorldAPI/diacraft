// Packaging only. Foundation bookmarks must describe the mounted HFS+ volume that will be compressed.
import Foundation
import ImageIO

enum ImageError: Error { case arguments, fileIdentity, staleBookmark, wrongTarget, density }

// A BSD device number can change on reattach. The HFS+ volume UUID and file number survive conversion.
func fileIdentity(_ url: URL) throws -> String {
    let attributes = try FileManager.default.attributesOfItem(atPath: url.path)
    guard let volume = try url.resourceValues(forKeys: [.volumeUUIDStringKey]).volumeUUIDString,
          let inode = attributes[.systemFileNumber] as? NSNumber else { throw ImageError.fileIdentity }
    return "\(volume)/\(inode.stringValue)"
}

func process(_ arguments: [String]) throws {
    guard arguments.count >= 4 else { throw ImageError.arguments }
    let background = URL(fileURLWithPath: arguments[2])
    let identity = try fileIdentity(background)
    switch arguments[1] {
    case "create" where arguments.count == 4:
        let data = try background.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil)
        try data.write(to: URL(fileURLWithPath: arguments[3]))
    case "verify":
        // Check the store reader's representation and the original Foundation bytes with the consumer's nil base.
        for path in arguments.dropFirst(3) {
            var stale = false
            let data = try Data(contentsOf: URL(fileURLWithPath: path))
            let resolved = try URL(resolvingBookmarkData: data, options: [.withoutUI, .withoutMounting],
                                   relativeTo: nil, bookmarkDataIsStale: &stale)
            guard !stale else { throw ImageError.staleBookmark }
            guard resolved.resolvingSymlinksInPath().standardizedFileURL == background.resolvingSymlinksInPath().standardizedFileURL,
                  try fileIdentity(resolved) == identity else { throw ImageError.wrongTarget }
        }
        guard let source = CGImageSourceCreateWithURL(background as CFURL, nil),
              CGImageSourceGetCount(source) == 2 else { throw ImageError.density }
        for (index, scale) in [1, 2].enumerated() {
            guard let image = CGImageSourceCreateImageAtIndex(source, index, nil),
                  image.width == 660 * scale, image.height == 400 * scale else { throw ImageError.density }
        }
    default:
        throw ImageError.arguments
    }
    print(identity)
}

do {
    try process(CommandLine.arguments)
} catch {
    FileHandle.standardError.write(Data("Disk image bookmark: \(error)\n".utf8))
    exit(1)
}
