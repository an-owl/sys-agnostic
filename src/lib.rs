pub mod virt_addr {
    use crate::def_page_iterator;

    /// This trait represents a canonical virtual memory address.
    ///
    /// Some trait methods cannot have default implementations because they may clobber any
    /// metadata these can be implemented automatically via [crate::address_defaults]
    pub trait VirtualAddress<A: crate::AddressType>: Copy + Clone + Eq + Ord {
        /// Takes a raw address and returns a canonised address.
        fn from_raw(addr: A) -> Option<Self>;

        fn is_aligned_to(&self, align: impl Into<A>) -> bool {
            self.align_down(align) == *self
        }

        fn align_down(self, alignment: impl Into<A>) -> Self;

        fn align_up(self, alignment: impl Into<A>) -> Self {
            let alignment = alignment.into();
            let d = self.align_down(alignment);
            if self == d {
                self
            } else {
                d.offset_up(alignment).unwrap() // This shouldn't fail unless this will cause the address to overflow
            }
        }

        fn align_down_to<T>(self) -> Self {
            let u: Option<A> = num::cast::cast(align_of::<T>());
            // SAFETY: This crate::tests::ok_casts guarantees that this will return Some
            self.align_down(unsafe { u.unwrap_unchecked() })
        }

        fn align_up_to<T>(self) -> Self {
            let u: Option<A> = num::cast::cast(align_of::<T>());
            // SAFETY: This crate::tests::ok_casts guarantees that this will return Some
            self.align_up(unsafe { u.unwrap_unchecked() })
        }

        fn is_null(&self) -> bool {
            self.into_raw() == num::zero()
        }

        /// Increments `self` by `by` bytes.
        /// Returns a result only if the result is a valid address.
        fn offset_up(self, by: impl Into<A>) -> Option<Self> {
            let new = Self::from_raw(self.into_raw() + by.into())?;
            if new < self { None } else { Some(new) }
        }

        /// Decrements `self` by `by` bytes.
        /// Returns a result only if the result is a valid address.
        fn offset_down(self, by: impl Into<A>) -> Option<Self> {
            let new = Self::from_raw(self.into_raw() - by.into())?;
            if new > self { None } else { Some(new) }
        }

        /// Returns the address of `self` this should not return any metadata if any is present even
        /// if that decanonises self.
        fn into_raw(self) -> A;

        /// Similar to [Self::from_raw] but *does* return canonised metadata.
        ///
        /// Default implementation returns calls [Self::into_raw]
        fn into_raw_canonical(self) -> A {
            self.into_raw()
        }
    }

    /// Represents a page of memory of the size and alignment of `1 << PAGE_OFFSET`.
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
    pub struct Page<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>> {
        base: V,
        _p: std::marker::PhantomData<A>,
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>>
        Page<PAGE_OFFSET, A, V>
    {
        pub const PAGE_SIZE: usize = 1 << PAGE_OFFSET;

        pub fn new_containing(address: V) -> Self {
            let base = address.align_down(num::one::<A>() << PAGE_OFFSET);
            Self {
                base,
                _p: core::marker::PhantomData,
            }
        }

        pub fn new_from_base(address: V) -> Option<Self> {
            if address.is_aligned_to(A::one() << PAGE_OFFSET) {
                Some(Self {
                    base: address,
                    _p: core::marker::PhantomData,
                })
            } else {
                None
            }
        }

        /// Returns the base address of the page.
        pub fn base(&self) -> V {
            self.base
        }

        /// Returns the last address of the page.
        ///
        /// e.g. if `page.base()` is `4096` and `PAGE_OFFSET` is `12` (page size of `4096`) then
        /// `page.end()` will return `8191`.
        pub fn end(&self) -> V {
            // This wont overflow, because that requires teh arch to have a non-page-aligned address boundary.
            self.base
                .offset_up((A::one() << PAGE_OFFSET) - A::one())
                .unwrap()
        }

        /// Returns [Self::PAGE_SIZE] but takes `self` for convenience.
        pub fn get_page_size(&self) -> usize {
            Self::PAGE_SIZE
        }

        pub fn checked_add(&self, rhs: impl Into<A>) -> Option<Self> {
            Some(Self {
                base: self
                    .base
                    .offset_up(rhs.into() * (A::one() << PAGE_OFFSET))?,
                _p: core::marker::PhantomData,
            })
        }

        pub fn checked_sub(&self, rhs: impl Into<A>) -> Option<Self> {
            Some(Self {
                base: self
                    .base
                    .offset_down(rhs.into() * (A::one() << PAGE_OFFSET))?,
                _p: core::marker::PhantomData,
            })
        }
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>> PartialEq<V>
        for Page<PAGE_OFFSET, A, V>
    {
        fn eq(&self, rhs: &V) -> bool {
            self.base.eq(rhs)
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>> PartialOrd<V>
        for Page<PAGE_OFFSET, A, V>
    {
        fn partial_cmp(&self, rhs: &V) -> Option<std::cmp::Ordering> {
            self.base.partial_cmp(rhs)
        }
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>> core::ops::Add<A>
        for Page<PAGE_OFFSET, A, V>
    {
        type Output = Self;

        fn add(self, rhs: A) -> Self::Output {
            self.checked_add(rhs).unwrap()
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>>
        core::ops::AddAssign<A> for Page<PAGE_OFFSET, A, V>
    {
        fn add_assign(&mut self, rhs: A) {
            *self = *self + rhs;
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>> core::ops::Sub<A>
        for Page<PAGE_OFFSET, A, V>
    {
        type Output = Self;

        fn sub(self, rhs: A) -> Self::Output {
            self.checked_sub(rhs).unwrap()
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: VirtualAddress<A>>
        core::ops::SubAssign<A> for Page<PAGE_OFFSET, A, V>
    {
        fn sub_assign(&mut self, rhs: A) {
            *self = *self - rhs;
        }
    }

    #[derive(Debug)]
    pub struct PageIterator<const PAGE_OFFSET: usize, A: crate::AddressType, P: VirtualAddress<A>> {
        start: Option<Page<PAGE_OFFSET, A, P>>,
        end: Option<Page<PAGE_OFFSET, A, P>>,
        incl: super::Inclusivity,
        _a: std::marker::PhantomData<A>,
    }

    def_page_iterator!(PageIterator,Page<PAGE_OFFSET,A,P>,VirtualAddress<A>);
}

pub mod physical_address {
    use crate::def_page_iterator;

    /// This trait represents a physical memory address.
    ///
    /// Physical memory address may need to be truncated or expanded for use in drivers,
    /// the [Self::cast] method will automatically cast between types.
    ///
    /// Some trait methods cannot have default implementations because they may clobber any
    /// metadata these can be implemented automatically via [crate::address_defaults]
    pub trait PhysicalAddress<A: crate::AddressType>: Copy + Clone + Eq + Ord {
        /// Returns a valid physical address from a raw address value.
        fn from_raw(addr: A) -> Option<Self>;

        fn align_down(self, alignment: impl Into<A>) -> Self;

        fn align_up(self, alignment: impl Into<A>) -> Self {
            let alignment = alignment.into();
            let d = self.align_down(alignment);
            if self == d {
                self
            } else {
                d.align_up(alignment)
            }
        }

        /// Increments `self` by `by` bytes.
        /// Returns a result only if the result is a valid address.
        fn offset_up(self, by: impl Into<A>) -> Option<Self> {
            let new = Self::from_raw(self.into_raw() + by.into())?;
            if new < self { None } else { Some(new) }
        }

        /// Decrements `self` by `by` bytes.
        /// Returns a result only if the result is a valid address.
        fn offset_down(self, by: impl Into<A>) -> Option<Self> {
            let new = Self::from_raw(self.into_raw() - by.into())?;
            if new > self { None } else { Some(new) }
        }

        /// Returns the raw value of `self`.
        fn into_raw(self) -> A;

        /// Casts self into another implementation of [PhysicalAddress].
        /// This will both truncate and extend addresses as well as cast into other (equal) types.
        ///
        /// This will only ever return `None` when truncating the address and the value of `self`
        /// is greater than `V::MAX`.
        fn cast<V: crate::AddressType, P: PhysicalAddress<V>>(self) -> Option<P> {
            let v = num::cast(self.into_raw())?;
            P::from_raw(v)
        }
    }

    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
    pub struct PhysicalFrame<const PAGE_OFFSET: usize, A: crate::AddressType, P: PhysicalAddress<A>> {
        base: P,
        _p: std::marker::PhantomData<A>,
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, P: PhysicalAddress<A>>
        PhysicalFrame<PAGE_OFFSET, A, P>
    {
        pub const PAGE_SIZE: usize = 1 << PAGE_OFFSET;

        pub fn new_containing(address: P) -> Self {
            let base = address.align_down(num::one::<A>() << PAGE_OFFSET);
            Self {
                base,
                _p: core::marker::PhantomData,
            }
        }

        pub fn new_from_base(address: P) -> Option<Self> {
            if address.align_down(A::one() << PAGE_OFFSET) == address {
                Some(Self {
                    base: address,
                    _p: core::marker::PhantomData,
                })
            } else {
                None
            }
        }

        /// Returns the base address of the page.
        pub fn base(&self) -> P {
            self.base
        }

        /// Returns the last address of the page.
        ///
        /// e.g. if `page.base()` is `4096` and `PAGE_OFFSET` is `12` (page size of `4096`) then
        /// `page.end()` will return `8191`.
        pub fn end(&self) -> P {
            // I dont expect that this can return a non-canonical address. Because I dont expect it to be possible for any architecture to not end on a page boundary
            self.base
                .offset_up((A::one() << PAGE_OFFSET) - A::one())
                .unwrap()
        }

        /// Returns [Self::PAGE_SIZE] but takes `self` for convenience.
        pub fn page_size(&self) -> usize {
            Self::PAGE_SIZE
        }

        pub fn checked_add(&self, rhs: impl Into<A>) -> Option<Self> {
            Some(Self {
                base: self
                    .base
                    .offset_up(rhs.into() * (A::one() << PAGE_OFFSET))?,
                _p: core::marker::PhantomData,
            })
        }

        pub fn checked_sub(&self, rhs: impl Into<A>) -> Option<Self> {
            Some(Self {
                base: self
                    .base
                    .offset_down(rhs.into() * (A::one() << PAGE_OFFSET))?,
                _p: core::marker::PhantomData,
            })
        }
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: PhysicalAddress<A>> core::ops::Add<A>
        for PhysicalFrame<PAGE_OFFSET, A, V>
    {
        type Output = Self;

        fn add(self, rhs: A) -> Self::Output {
            self.checked_add(rhs).unwrap()
        }
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: PhysicalAddress<A>>
        core::ops::AddAssign<A> for PhysicalFrame<PAGE_OFFSET, A, V>
    {
        fn add_assign(&mut self, rhs: A) {
            *self = *self + rhs;
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: PhysicalAddress<A>> core::ops::Sub<A>
        for PhysicalFrame<PAGE_OFFSET, A, V>
    {
        type Output = Self;

        fn sub(self, rhs: A) -> Self::Output {
            self.checked_sub(rhs).unwrap()
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: PhysicalAddress<A>>
        core::ops::SubAssign<A> for PhysicalFrame<PAGE_OFFSET, A, V>
    {
        fn sub_assign(&mut self, rhs: A) {
            *self = *self - rhs;
        }
    }
    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: PhysicalAddress<A>> PartialEq<V>
        for PhysicalFrame<PAGE_OFFSET, A, V>
    {
        fn eq(&self, other: &V) -> bool {
            self.base.eq(other)
        }
    }

    impl<const PAGE_OFFSET: usize, A: crate::AddressType, V: PhysicalAddress<A>> PartialOrd<V>
        for PhysicalFrame<PAGE_OFFSET, A, V>
    {
        fn partial_cmp(&self, other: &V) -> Option<core::cmp::Ordering> {
            self.base.partial_cmp(other)
        }
    }

    #[derive(Debug)]
    pub struct FrameIterator<const PAGE_OFFSET: usize, A: crate::AddressType, P: PhysicalAddress<A>> {
        start: Option<PhysicalFrame<PAGE_OFFSET, A, P>>,
        end: Option<PhysicalFrame<PAGE_OFFSET, A, P>>,
        incl: super::Inclusivity,
        _a: std::marker::PhantomData<A>,
    }

    def_page_iterator!(FrameIterator,PhysicalFrame<PAGE_OFFSET,A,P>,PhysicalAddress<A>);
}

#[macro_export]
#[cfg(feature = "default_impl_macros")]
macro_rules! address_defaults {
    (self.$a_ident:ident) => {
        (@align $a_ident)
    };
    (@align $a_ident:ident) => {
        fn align_to(self, alignment: impl Into<A>) -> Self {
            let alignment = alignment.into();
            self.$a_ident & !(alignment - num::One::one())
        }
    };
    (@offeset_up $a_ident:ident) => {
        fn offset(self, by: impl Into<A>) -> Self {
            self.$a_ident + by.into()
        }
    };
    (@offeset_down $a_ident:ident) => {
        fn offset(self, by: impl Into<A>) -> Self {
            self.$a_ident - by.into()
        }
    };
}

pub trait AddressType:
    num::Unsigned
    + num::Integer
    + Copy
    + Clone
    + core::ops::Not
    + num::NumCast
    + core::ops::Shl<usize, Output = Self>
    + core::ops::Shr<usize, Output = Self>
{
}

impl<T> AddressType for T where
    T: num::Unsigned
        + num::Integer
        + Copy
        + Clone
        + core::ops::Not
        + num::NumCast
        + core::ops::Shl<usize, Output = Self>
        + core::ops::Shr<usize, Output = Self>
{
}

macro_rules! def_page_iterator {
    ($name:ident,$page_ty:ty,$addr_trait:path) => {


        def_page_iterator!(@range,$name,$page_ty,$addr_trait);
        def_page_iterator!(@range_inclusive,$name,$page_ty,$addr_trait);
        def_page_iterator!(@iterator,$name,$page_ty,$addr_trait);
        def_page_iterator!(@de_iterator,$name,$page_ty,$addr_trait);
    };

    (@range,$name:ident,$page_ty:ty,$addr_trait:path) => {
        impl<const PAGE_OFFSET: usize, A: $crate::AddressType, P: $addr_trait> From<::core::ops::Range<$page_ty>> for $name<PAGE_OFFSET, A, P> {
            fn from(value: ::core::ops::Range<$page_ty>) -> Self {
                Self {
                    start: Some(value.start),
                    end: Some(value.end),
                    incl: $crate::Inclusivity::NonInclusive,
                    _a: core::marker::PhantomData,
                }
            }
        }
    };

    (@range_inclusive,$name:ident,$page_ty:ty,$addr_trait:path) => {
        impl<const PAGE_OFFSET: usize, A: $crate::AddressType, P: $addr_trait> From<::core::ops::RangeInclusive<$page_ty>> for $name<PAGE_OFFSET, A, P> {
            fn from(value: ::core::ops::RangeInclusive<$page_ty>) -> Self {
                Self {
                    start: Some(*value.start()),
                    end: Some(*value.end()),
                    incl: $crate::Inclusivity::Inclusive,
                    _a: core::marker::PhantomData,
                }
            }
        }
    };

    (@iterator,$name:ident,$page_ty:ty,$addr_trait:path) => {
        impl<const PAGE_OFFSET: usize, A: $crate::AddressType, P: $addr_trait> ::core::iter::Iterator for $name<PAGE_OFFSET, A, P> {
            type Item = $page_ty;

            fn next(&mut self) -> Option<Self::Item> {
                if self.incl.exhausted(self.start?, self.end?) {
                    return None;
                }
                let r = self.start;
                self.start = self.start.map(|i| i.checked_add(A::one())).flatten();
                r
            }

            // Note that address cannon rules may cause the iterator to return early
            fn size_hint(&self) -> (usize, Option<usize>) {
                let Some(start) = self.start else {return (0, Some(0))};
                let Some(end) = self.end else {return (0, Some(0))};
                let byte_range: A = end.base().into_raw() - start.base().into_raw();
                let page_range = num::cast(byte_range / (A::one() << PAGE_OFFSET)).unwrap_or(0);
                (page_range,Some(page_range))
            }

            // todo: How do we detect non-canonical regions so we can calculate nth,last,max faster.
            // See commit #4a9ef13f

            fn min(self) -> Option<Self::Item> {
                self.start
            }
        }
    };

    (@de_iterator,$name:ident,$page_ty:ty,$addr_trait:path) => {
        impl <const PAGE_OFFSET: usize, A: $crate::AddressType, P: $addr_trait> ::core::iter::DoubleEndedIterator for $name<PAGE_OFFSET, A, P> {
            fn next_back(&mut self) -> Option<Self::Item> {
                if self.incl.exhausted(self.start, self.end) {
                    match self.incl {
                        $crate::Inclusivity::NonInclusive => {
                            self.end = self.end.map(|i| i.checked_sub(A::one())).flatten();
                            self.end
                        },
                        $crate::Inclusivity::Inclusive => {
                            let Some(end) = self.end else {return None};
                            core::mem::replace(&mut self.end, end.checked_sub(A::one()))
                        }
                    }
                } else {
                    None
                }
            }

            fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
                match self.end.map(|i| i.checked_sub(num::cast::<_,A>(n).expect("Out of bounds"))).flatten() {
                    Some(r) => {
                        self.end = self.end.map(|i| i.checked_sub(num::cast::<_,A>(n).expect("Out of bounds")+A::one()).unwrap_or(r));
                        return Some(r)
                    },
                    None => {
                        self.end = self.start;
                        return None
                    },
                }
            }
        }
    };
}
pub(crate) use def_page_iterator;

// note: this exists because I'm to damn lazy to change the macro
// It's easier to add this than to think about how to get the iterators to work with (non)inclusive markers.
#[derive(Debug, Copy, Clone)]
enum Inclusivity {
    NonInclusive,
    Inclusive,
}

impl Inclusivity {
    fn exhausted<A: Ord>(&self, start: A, end: A) -> bool {
        match self {
            Inclusivity::NonInclusive => start >= end,
            Inclusivity::Inclusive => start > end,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::physical_address::PhysicalAddress;
    use crate::virt_addr::VirtualAddress;

    #[test]
    #[ignore]
    fn cast() {
        let _: u8 = num::cast::cast(8usize).unwrap();
        let _: u16 = num::cast::cast(8usize).unwrap();
        let _: u32 = num::cast::cast(8usize).unwrap();
        let _: u64 = num::cast::cast(8usize).unwrap();
        let _: u128 = num::cast::cast(8usize).unwrap();
    }

    impl PhysicalAddress<u64> for x86_64::PhysAddr {
        fn from_raw(addr: u64) -> Option<Self> {
            Some(Self::new(addr))
        }

        fn align_down(self, alignment: impl Into<u64>) -> Self {
            self.align_down(alignment)
        }

        fn offset_up(self, by: impl Into<u64>) -> Option<Self> {
            Some(self + by.into())
        }

        fn offset_down(self, by: impl Into<u64>) -> Option<Self> {
            Some(self - by.into())
        }

        fn into_raw(self) -> u64 {
            self.as_u64()
        }
    }

    #[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
    struct SmallPhysAddr(u32);
    impl PhysicalAddress<u32> for SmallPhysAddr {
        fn from_raw(addr: u32) -> Option<Self> {
            Some(Self(addr))
        }

        fn align_down(self, alignment: impl Into<u32>) -> Self {
            let mask = !(alignment.into() - 1);
            Self(self.0 & mask)
        }

        fn into_raw(self) -> u32 {
            self.0
        }
    }

    impl VirtualAddress<u64> for x86_64::VirtAddr {
        fn from_raw(addr: u64) -> Option<Self> {
            Self::try_new(addr).ok()
        }

        fn align_down(self, alignment: impl Into<u64>) -> Self {
            self.align_down(alignment)
        }

        fn into_raw(self) -> u64 {
            self.as_u64()
        }
    }

    #[test]
    fn phys_addr_arithmatic() {
        let a = x86_64::PhysAddr::from_raw(0xdeadbeef).unwrap();
        assert_eq!(
            a.align_up(16u64),
            x86_64::PhysAddr::from_raw(0xdeadbef0).unwrap()
        );
        assert_eq!(
            a.align_down(16u64),
            x86_64::PhysAddr::from_raw(0xdeadbee0).unwrap()
        );

        assert_eq!(a.offset_up(1u64), x86_64::PhysAddr::from_raw(0xdeadbef0));
        assert_eq!(a.offset_down(1u64), x86_64::PhysAddr::from_raw(0xdeadbeee));

        assert_eq!(a.into_raw(), 0xdeadbeef);
    }

    #[test]
    fn casting() {
        let long = x86_64::PhysAddr::from_raw(0xdeadbeef).unwrap();
        let short: SmallPhysAddr = long.cast().unwrap();
        assert_eq!(short.into_raw(), 0xdeadbeef);
    }

    #[test]
    fn virt_addr_arithmatic() {
        let a = x86_64::VirtAddr::from_raw(0xdeadbeef).unwrap();
        assert_eq!(
            a.align_up(16u64),
            x86_64::VirtAddr::from_raw(0xdeadbef0).unwrap()
        );
        assert_eq!(
            a.align_down(16u64),
            x86_64::VirtAddr::from_raw(0xdeadbee0).unwrap()
        );

        assert_eq!(a.offset_up(1u64), x86_64::VirtAddr::from_raw(0xdeadbef0));
        assert_eq!(a.offset_down(1u64), x86_64::VirtAddr::from_raw(0xdeadbeee));

        assert_eq!(a.into_raw(), 0xdeadbeef);
    }

    #[test]
    #[should_panic]
    fn non_cannon_offset() {
        let a = x86_64::VirtAddr::from_raw(0x7fff_ffff_ffff).unwrap();
        a.offset_up(1u64).unwrap();
    }

    #[test]
    fn page_basics() {
        let page =
            crate::virt_addr::Page::<12, _, _>::new_containing(x86_64::VirtAddr::new(0xdeadbeef));
        assert_eq!(page, x86_64::VirtAddr::new(0xdeadb000));

        assert_eq!(page.end(), x86_64::VirtAddr::new(0xdeadbfff));
        assert_eq!(page.base(), x86_64::VirtAddr::new(0xdeadb000));

        assert_eq!(page + 1, x86_64::VirtAddr::new(0xdeadc000));
        assert_eq!(page - 1, x86_64::VirtAddr::new(0xdeada000));

        assert_eq!(
            crate::virt_addr::Page::<12, _, _>::new_containing(x86_64::VirtAddr::new(
                0x7fff_ffff_ffff
            ))
            .checked_add(1u64),
            None
        );
        assert_eq!(
            crate::virt_addr::Page::<12, _, _>::new_containing(x86_64::VirtAddr::new(
                0xFFFF800000000000
            ))
            .checked_sub(1u64),
            None
        );
    }

    #[test]
    #[should_panic]
    fn page_from_bad_addr() {
        crate::virt_addr::Page::<12, _, _>::new_from_base(x86_64::VirtAddr::new(0xdeadbeef))
            .unwrap();
    }

    #[test]
    fn frame_basics() {
        let page = crate::physical_address::PhysicalFrame::<12, _, _>::new_containing(
            x86_64::PhysAddr::new(0xdeadbeef),
        );
        assert_eq!(page, x86_64::PhysAddr::new(0xdeadb000));

        assert_eq!(page.end(), x86_64::PhysAddr::new(0xdeadbfff));
        assert_eq!(page.base(), x86_64::PhysAddr::new(0xdeadb000));

        assert_eq!(page + 1, x86_64::PhysAddr::new(0xdeadc000));
        assert_eq!(page - 1, x86_64::PhysAddr::new(0xdeada000));
    }

    #[test]
    #[should_panic]
    fn frame_from_bad_addr() {
        crate::physical_address::PhysicalFrame::<12, _, _>::new_from_base(x86_64::PhysAddr::new(
            0xdeadbeef,
        ))
        .unwrap();
    }

    #[test]
    fn page_iter() {
        let range_start =
            crate::virt_addr::Page::<12, _, _>::new_from_base(x86_64::VirtAddr::new(0x0)).unwrap();
        let range_end =
            crate::virt_addr::Page::new_from_base(x86_64::VirtAddr::new(0x20_0000)).unwrap();

        let mut max = range_start;
        for i in crate::virt_addr::PageIterator::from(range_start..range_end) {
            max = max.max(i)
        }
        assert_eq!(max, range_end - 1);

        for i in crate::virt_addr::PageIterator::from(range_start..=range_end) {
            max = max.max(i)
        }
        assert_eq!(max, range_end);

        assert_eq!(
            crate::virt_addr::PageIterator::from(range_start..range_end).count(),
            512
        );
        assert_eq!(
            crate::virt_addr::PageIterator::from(range_start..=range_end)
                .min()
                .unwrap(),
            range_start
        );
        assert_eq!(
            crate::virt_addr::PageIterator::from(range_start..=range_end)
                .max()
                .unwrap(),
            range_end
        );
    }

    #[test]
    fn frame_iter() {
        let range_start = crate::physical_address::PhysicalFrame::<12, _, _>::new_from_base(
            x86_64::PhysAddr::new(0x0),
        )
        .unwrap();
        let range_end =
            crate::physical_address::PhysicalFrame::new_from_base(x86_64::PhysAddr::new(0x20_0000))
                .unwrap();

        let mut max = range_start;
        for i in crate::physical_address::FrameIterator::from(range_start..range_end) {
            max = max.max(i)
        }
        assert_eq!(max, range_end - 1);

        for i in crate::physical_address::FrameIterator::from(range_start..=range_end) {
            max = max.max(i)
        }
        assert_eq!(max, range_end);

        assert_eq!(
            crate::physical_address::FrameIterator::from(range_start..range_end).count(),
            512
        );
        assert_eq!(
            crate::physical_address::FrameIterator::from(range_start..=range_end)
                .min()
                .unwrap(),
            range_start
        );
        assert_eq!(
            crate::physical_address::FrameIterator::from(range_start..=range_end)
                .max()
                .unwrap(),
            range_end
        );
    }

    #[test]
    fn iter_hits_non_canonical() {
        let start = crate::virt_addr::Page::<12, _, _>::new_from_base(x86_64::VirtAddr::new(
            0x7fff_ffff_0000,
        ))
        .unwrap();
        let end = crate::virt_addr::Page::<12, _, _>::new_from_base(x86_64::VirtAddr::new(
            0xFFFF800000000000,
        ))
        .unwrap();

        assert_eq!(
            crate::virt_addr::PageIterator::from(start..=end)
                .max()
                .unwrap(),
            crate::virt_addr::Page::new_from_base(x86_64::VirtAddr::new(0x7fff_ffff_f000)).unwrap()
        );
    }

    #[test]
    fn page_iterator_double_ended() {
        use x86_64::VirtAddr;
        let start = crate::virt_addr::Page::<12, _, _>::new_from_base(VirtAddr::new(0)).unwrap();
        let end =
            crate::virt_addr::Page::<12, _, _>::new_from_base(VirtAddr::new(0x1_0000)).unwrap();
        let mut iter = crate::virt_addr::PageIterator::from(start..end);

        assert_eq!(iter.next().unwrap(), VirtAddr::new(0));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0xf000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x1000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0xe000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x2000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0xd000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x3000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0xc000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x4000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0xb000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x5000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0xa000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x6000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0x9000));
        assert_eq!(iter.next().unwrap(), VirtAddr::new(0x7000));
        assert_eq!(iter.next_back().unwrap(), VirtAddr::new(0x8000));
        assert_eq!(iter.next(), None);
    }
}
