//! The storage facts of one file, asked by its reference (`StorageProvider::stat_by_ref`).
//!
//! Pattern: Value Object (immutable, compared by value; built only from what the provider really knows).

use crate::blob_store::ImageSize;
use crate::entry::Entry;
use fs_kernel_types::{FileRef, MediaType, PersonRef};

/// A number of bytes (a size is a quantity, never a bare number a caller must interpret).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteCount(u64);

impl ByteCount {
    /// This many bytes.
    #[must_use]
    pub fn new(bytes: u64) -> Self {
        Self(bytes)
    }
    /// The count as a number, for the outer edge (wire, display).
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

/// What a storage provider knows about one file: the file (with its checksum), its size, its media type and whose it is.
///
/// Consumers: picture, map offline regions, sound (they hold a [`FileRef`] and need the size and owner without a path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageFacts {
    file_ref: FileRef,
    size: ByteCount,
    media_type: MediaType,
    owner: PersonRef,
    image: Option<ImageSize>,
}

impl StorageFacts {
    /// The facts of a file.
    #[must_use]
    pub fn new(
        file_ref: FileRef,
        size: ByteCount,
        media_type: MediaType,
        owner: PersonRef,
    ) -> Self {
        Self {
            file_ref,
            size,
            media_type,
            owner,
            image: None,
        }
    }
    /// These facts with the size of the picture (measured from its header at store time; `stat_by_ref` of a blob gives it back).
    #[must_use]
    pub fn with_image(mut self, image: ImageSize) -> Self {
        self.image = Some(image);
        self
    }
    /// The picture's size, when the bytes are a picture whose header could be read (never a crash on a broken header: no size).
    #[must_use]
    pub fn image(&self) -> Option<ImageSize> {
        self.image
    }
    /// The facts of an entry that is a known file: `None` when the entry lacks the file reference, the size or the media
    /// type (a folder, a link, a foreign file that is not imported yet).
    #[must_use]
    pub fn of_entry(entry: &Entry) -> Option<Self> {
        Some(Self::new(
            entry.file_ref.clone()?,
            ByteCount::new(entry.size?),
            entry.media_type.clone()?,
            entry.owner.clone(),
        ))
    }
    /// The file.
    #[must_use]
    pub fn file_ref(&self) -> &FileRef {
        &self.file_ref
    }
    /// The size in bytes.
    #[must_use]
    pub fn size(&self) -> ByteCount {
        self.size
    }
    /// The media type.
    #[must_use]
    pub fn media_type(&self) -> &MediaType {
        &self.media_type
    }
    /// Whose it is: a person or a group (an AI never). The owner of the ENTRY found, not of the bytes: several owners
    /// may hold the same bytes, so a caller never takes the owner of a NEW record from here (that comes from the
    /// caller's context at the door); `stat_by_ref` only proves that the file exists and is visible, and gives its size
    /// and type.
    #[must_use]
    pub fn owner(&self) -> &PersonRef {
        &self.owner
    }
}
