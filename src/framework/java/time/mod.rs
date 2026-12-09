use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::core_impl as java_core;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_ENUM, ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC,
};

const INSTANT_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "now",
        proto: "()Ljava/time/Instant;",
        handler: instant_now,
    },
    MethodSpec {
        name: "ofEpochMilli",
        proto: "(J)Ljava/time/Instant;",
        handler: instant_of_epoch_milli,
    },
    MethodSpec {
        name: "ofEpochSecond",
        proto: "(J)Ljava/time/Instant;",
        handler: instant_of_epoch_second,
    },
    MethodSpec {
        name: "ofEpochSecond",
        proto: "(JJ)Ljava/time/Instant;",
        handler: instant_of_epoch_second_nano,
    },
    MethodSpec {
        name: "toEpochMilli",
        proto: "()J",
        handler: instant_to_epoch_milli,
    },
    MethodSpec {
        name: "getEpochSecond",
        proto: "()J",
        handler: instant_get_epoch_second,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: instant_get_nano,
    },
    MethodSpec {
        name: "atZone",
        proto: "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        handler: instant_at_zone,
    },
];

const ZONE_ID_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "of",
        proto: "(Ljava/lang/String;)Ljava/time/ZoneId;",
        handler: zone_id_of,
    },
    MethodSpec {
        name: "systemDefault",
        proto: "()Ljava/time/ZoneId;",
        handler: zone_id_system_default,
    },
    MethodSpec {
        name: "getId",
        proto: "()Ljava/lang/String;",
        handler: zone_id_get_id,
    },
    MethodSpec {
        name: "getRules",
        proto: "()Ljava/time/zone/ZoneRules;",
        handler: zone_id_get_rules,
    },
];

const ZONE_OFFSET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "getTotalSeconds",
        proto: "()I",
        handler: zone_offset_get_total_seconds,
    },
    MethodSpec {
        name: "ofTotalSeconds",
        proto: "(I)Ljava/time/ZoneOffset;",
        handler: zone_offset_of_total_seconds,
    },
];

const ZONE_RULES_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "isFixedOffset",
        proto: "()Z",
        handler: zone_rules_is_fixed_offset,
    },
    MethodSpec {
        name: "getOffset",
        proto: "(Ljava/time/Instant;)Ljava/time/ZoneOffset;",
        handler: zone_rules_get_offset,
    },
];

const LOCAL_DATE_TIME_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "ofInstant",
        proto: "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/LocalDateTime;",
        handler: ldt_of_instant,
    },
    MethodSpec {
        name: "atZone",
        proto: "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        handler: ldt_at_zone,
    },
    MethodSpec {
        name: "toLocalDate",
        proto: "()Ljava/time/LocalDate;",
        handler: ldt_to_local_date,
    },
    MethodSpec {
        name: "toLocalTime",
        proto: "()Ljava/time/LocalTime;",
        handler: ldt_to_local_time,
    },
    MethodSpec {
        name: "toEpochSecond",
        proto: "(Ljava/time/ZoneOffset;)J",
        handler: ldt_to_epoch_second,
    },
    MethodSpec {
        name: "getYear",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getMonthValue",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getDayOfMonth",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getHour",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getMinute",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getSecond",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: ldt_component,
    },
];

const ZONED_DATE_TIME_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "getYear",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getMonthValue",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getDayOfMonth",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getHour",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getMinute",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getSecond",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "withDayOfMonth",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withMonth",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withYear",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withHour",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withMinute",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withSecond",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusDays",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusDays",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusWeeks",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusWeeks",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusMonths",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusMonths",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusYears",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusYears",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "getDayOfWeek",
        proto: "()Ljava/time/DayOfWeek;",
        handler: zdt_get_day_of_week,
    },
    MethodSpec {
        name: "getMonth",
        proto: "()Ljava/time/Month;",
        handler: zdt_get_month,
    },
    MethodSpec {
        name: "toLocalDate",
        proto: "()Ljava/time/LocalDate;",
        handler: zdt_to_local_date,
    },
    MethodSpec {
        name: "toLocalDateTime",
        proto: "()Ljava/time/LocalDateTime;",
        handler: zdt_to_local_date_time,
    },
    MethodSpec {
        name: "toInstant",
        proto: "()Ljava/time/Instant;",
        handler: zdt_to_instant,
    },
    MethodSpec {
        name: "toEpochSecond",
        proto: "()J",
        handler: zdt_to_epoch_second,
    },
];

const LOCAL_DATE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "of",
        proto: "(III)Ljava/time/LocalDate;",
        handler: local_date_of,
    },
    MethodSpec {
        name: "getYear",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getMonthValue",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getDayOfMonth",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "lengthOfMonth",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "toEpochDay",
        proto: "()J",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getDayOfWeek",
        proto: "()Ljava/time/DayOfWeek;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getMonth",
        proto: "()Ljava/time/Month;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusDays",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusDays",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusWeeks",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusWeeks",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusMonths",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusMonths",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusYears",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusYears",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "withDayOfMonth",
        proto: "(I)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "withMonth",
        proto: "(I)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "withYear",
        proto: "(I)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "isBefore",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "isAfter",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "isEqual",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/lang/Object;)I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "equals",
        proto: "(Ljava/lang/Object;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "atTime",
        proto: "(Ljava/time/LocalTime;)Ljava/time/LocalDateTime;",
        handler: local_date_at_time,
    },
    MethodSpec {
        name: "atStartOfDay",
        proto: "()Ljava/time/LocalDateTime;",
        handler: local_date_at_start_of_day,
    },
];

const LOCAL_TIME_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "of",
        proto: "(II)Ljava/time/LocalTime;",
        handler: local_time_of,
    },
    MethodSpec {
        name: "of",
        proto: "(III)Ljava/time/LocalTime;",
        handler: local_time_of,
    },
    MethodSpec {
        name: "of",
        proto: "(IIII)Ljava/time/LocalTime;",
        handler: local_time_of,
    },
    // cite: libcore LocalTime.java#ofNanoOfDay
    MethodSpec {
        name: "ofNanoOfDay",
        proto: "(J)Ljava/time/LocalTime;",
        handler: local_time_of_nano_of_day,
    },
    MethodSpec {
        name: "getHour",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "getMinute",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "getSecond",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "toSecondOfDay",
        proto: "()I",
        handler: local_time_component,
    },
    // cite: libcore LocalTime.java#toNanoOfDay
    MethodSpec {
        name: "toNanoOfDay",
        proto: "()J",
        handler: local_time_to_nano_of_day,
    },
    // cite: libcore LocalTime.java#format
    MethodSpec {
        name: "format",
        proto: "(Ljava/time/format/DateTimeFormatter;)Ljava/lang/String;",
        handler: local_time_format,
    },
];

// cite: libcore Duration.java#Duration, ZERO, ofMillis, ofSeconds, ofNanos, toNanos, toMillis, getSeconds, getNano, isZero, isNegative, compareTo
const DURATION_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "ofMillis",
        proto: "(J)Ljava/time/Duration;",
        handler: duration_of_millis,
    },
    MethodSpec {
        name: "ofSeconds",
        proto: "(J)Ljava/time/Duration;",
        handler: duration_of_seconds,
    },
    MethodSpec {
        name: "ofSeconds",
        proto: "(JJ)Ljava/time/Duration;",
        handler: duration_of_seconds_nano,
    },
    MethodSpec {
        name: "ofNanos",
        proto: "(J)Ljava/time/Duration;",
        handler: duration_of_nanos,
    },
    MethodSpec {
        name: "toNanos",
        proto: "()J",
        handler: duration_to_nanos,
    },
    MethodSpec {
        name: "toMillis",
        proto: "()J",
        handler: duration_to_millis,
    },
    MethodSpec {
        name: "getSeconds",
        proto: "()J",
        handler: duration_get_seconds,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: duration_get_nano,
    },
    MethodSpec {
        name: "isZero",
        proto: "()Z",
        handler: duration_is_zero,
    },
    MethodSpec {
        name: "isNegative",
        proto: "()Z",
        handler: duration_is_negative,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/time/Duration;)I",
        handler: duration_compare_to,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/lang/Object;)I",
        handler: duration_compare_to,
    },
    MethodSpec {
        name: "equals",
        proto: "(Ljava/lang/Object;)Z",
        handler: duration_equals,
    },
];

// cite: libcore DateTimeFormatter.java#DateTimeFormatter, ofPattern, withLocale, format
const DATE_TIME_FORMATTER_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "ofPattern",
        proto: "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatter;",
        handler: date_time_formatter_of_pattern,
    },
    MethodSpec {
        name: "ofPattern",
        proto: "(Ljava/lang/String;Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;",
        handler: date_time_formatter_of_pattern,
    },
    MethodSpec {
        name: "withLocale",
        proto: "(Ljava/util/Locale;)Ljava/time/format/DateTimeFormatter;",
        handler: date_time_formatter_with_locale,
    },
    MethodSpec {
        name: "format",
        proto: "(Ljava/time/temporal/TemporalAccessor;)Ljava/lang/String;",
        handler: date_time_formatter_format,
    },
];

// cite: libcore TemporalAccessor.java#TemporalAccessor
// cite: libcore Temporal.java#Temporal
// cite: libcore TemporalAdjuster.java#TemporalAdjuster
// cite: libcore ChronoLocalDate.java#ChronoLocalDate
// cite: libcore ChronoLocalDateTime.java#ChronoLocalDateTime
// cite: libcore ChronoZonedDateTime.java#ChronoZonedDateTime
// cite: libcore Instant.java#Instant
// cite: libcore ZoneId.java#ZoneId
// cite: libcore ZoneOffset.java#ZoneOffset, UTC, MIN, MAX
// cite: libcore ZoneRules.java#ZoneRules
// cite: libcore LocalDateTime.java#LocalDateTime
// cite: libcore ZonedDateTime.java#ZonedDateTime
// cite: libcore LocalDate.java#LocalDate
// cite: libcore LocalTime.java#LocalTime, MIN, MAX, MIDNIGHT, NOON
// cite: libcore WeekFields.java#WeekFields
// cite: libcore DayOfWeek.java#DayOfWeek, ENUMS
// cite: libcore Month.java#Month, ENUMS
// cite: libcore TextStyle.java#TextStyle
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/TemporalAccessor;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/Temporal;",
        superclass: None,
        interfaces: &["Ljava/time/temporal/TemporalAccessor;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/TemporalAdjuster;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/chrono/ChronoLocalDate;",
        superclass: None,
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/chrono/ChronoLocalDateTime;",
        superclass: None,
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "toEpochSecond",
            proto: "(Ljava/time/ZoneOffset;)J",
            handler: ldt_to_epoch_second,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/chrono/ChronoZonedDateTime;",
        superclass: None,
        interfaces: &["Ljava/time/temporal/Temporal;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "toInstant",
                proto: "()Ljava/time/Instant;",
                handler: zdt_to_instant,
            },
            MethodSpec {
                name: "toEpochSecond",
                proto: "()J",
                handler: zdt_to_epoch_second,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/Instant;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: INSTANT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/ZoneId;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ZONE_ID_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/ZoneOffset;",
        superclass: Some("Ljava/time/ZoneId;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAccessor;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "UTC",
                type_descriptor: "Ljava/time/ZoneOffset;",
                value: StaticFieldValue::Dynamic(zone_offset_utc),
            },
            StaticFieldSpec {
                name: "MIN",
                type_descriptor: "Ljava/time/ZoneOffset;",
                value: StaticFieldValue::Dynamic(zone_offset_min),
            },
            StaticFieldSpec {
                name: "MAX",
                type_descriptor: "Ljava/time/ZoneOffset;",
                value: StaticFieldValue::Dynamic(zone_offset_max),
            },
        ],
        instance_fields: &[],
        methods: ZONE_OFFSET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/zone/ZoneRules;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ZONE_RULES_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/LocalDateTime;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/time/chrono/ChronoLocalDateTime;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: LOCAL_DATE_TIME_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/ZonedDateTime;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/chrono/ChronoZonedDateTime;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ZONED_DATE_TIME_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/LocalDate;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/time/chrono/ChronoLocalDate;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: LOCAL_DATE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/LocalTime;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "MIN",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_midnight),
            },
            StaticFieldSpec {
                name: "MIDNIGHT",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_midnight),
            },
            StaticFieldSpec {
                name: "NOON",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_noon),
            },
            StaticFieldSpec {
                name: "MAX",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_max),
            },
        ],
        instance_fields: &[],
        methods: LOCAL_TIME_METHODS,
    },
    // cite: libcore DateTimeException.java#DateTimeException
    // cite: libcore UnsupportedTemporalTypeException.java#UnsupportedTemporalTypeException
    // cite: libcore TemporalAmount.java#TemporalAmount
    FrameworkClassSpec {
        descriptor: "Ljava/time/DateTimeException;",
        superclass: Some("Ljava/lang/RuntimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/UnsupportedTemporalTypeException;",
        superclass: Some("Ljava/time/DateTimeException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/TemporalAmount;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/Duration;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAmount;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[StaticFieldSpec {
            name: "ZERO",
            type_descriptor: "Ljava/time/Duration;",
            value: StaticFieldValue::Dynamic(duration_zero),
        }],
        instance_fields: &[],
        methods: DURATION_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/format/DateTimeFormatter;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: DATE_TIME_FORMATTER_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/WeekFields;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "of",
                proto: "(Ljava/util/Locale;)Ljava/time/temporal/WeekFields;",
                handler: week_fields_of,
            },
            MethodSpec {
                name: "getFirstDayOfWeek",
                proto: "()Ljava/time/DayOfWeek;",
                handler: week_fields_first_day,
            },
            MethodSpec {
                name: "getMinimalDaysInFirstWeek",
                proto: "()I",
                handler: week_fields_min_days,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/DayOfWeek;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAccessor;",
            "Ljava/time/temporal/TemporalAdjuster;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "MONDAY",
            "TUESDAY",
            "WEDNESDAY",
            "THURSDAY",
            "FRIDAY",
            "SATURDAY",
            "SUNDAY",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "values",
                proto: "()[Ljava/time/DayOfWeek;",
                handler: day_of_week_values,
            },
            MethodSpec {
                name: "getValue",
                proto: "()I",
                handler: day_of_week_get_value,
            },
            MethodSpec {
                name: "getDisplayName",
                proto: "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;",
                handler: day_of_week_get_display_name,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/Month;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAccessor;",
            "Ljava/time/temporal/TemporalAdjuster;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "JANUARY",
            "FEBRUARY",
            "MARCH",
            "APRIL",
            "MAY",
            "JUNE",
            "JULY",
            "AUGUST",
            "SEPTEMBER",
            "OCTOBER",
            "NOVEMBER",
            "DECEMBER",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "values",
                proto: "()[Ljava/time/Month;",
                handler: month_values,
            },
            MethodSpec {
                name: "getValue",
                proto: "()I",
                handler: month_get_value,
            },
            MethodSpec {
                name: "getDisplayName",
                proto: "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;",
                handler: month_get_display_name,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/format/TextStyle;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "FULL",
            "FULL_STANDALONE",
            "SHORT",
            "SHORT_STANDALONE",
            "NARROW",
            "NARROW_STANDALONE",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn zone_offset_utc(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/ZoneOffset;:0",
    )))
}
fn zone_offset_min(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/ZoneOffset;:-64800",
    )))
}
fn zone_offset_max(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/ZoneOffset;:64800",
    )))
}

fn local_time_midnight(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/LocalTime;:0:0",
    )))
}
fn local_time_noon(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/LocalTime;:43200:0",
    )))
}
fn local_time_max(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/LocalTime;:86399:999999999",
    )))
}

fn instant_now(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.vm().instant_now())))
}

fn instant_of_epoch_milli(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_of_epoch_milli(invocation)
        .map(DexExecutionResult::Value))
}

fn instant_of_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_of_epoch_second(invocation, false)
        .map(DexExecutionResult::Value))
}

fn instant_of_epoch_second_nano(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_of_epoch_second(invocation, true)
        .map(DexExecutionResult::Value))
}

fn instant_to_epoch_milli(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_to_epoch_milli(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn instant_get_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_epoch_second(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn instant_get_nano(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_nano(invocation)
        .map(DexExecutionResult::Int))
}

fn instant_at_zone(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Instant.java#atZone
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_at_zone(invocation)
        .map(DexExecutionResult::Value))
}

fn zone_id_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zone_id_of(invocation)
        .map(DexExecutionResult::Value))
}

fn zone_id_system_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#systemDefault
    Ok(Some(DexExecutionResult::Value(
        call.vm().zone_id_system_default(),
    )))
}

fn zone_id_get_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#getId
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zone_id_get_id(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn zone_id_get_rules(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#getRules
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zone_id_get_rules(invocation)
        .map(DexExecutionResult::Value))
}

fn zone_offset_get_total_seconds(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneOffset.java#getTotalSeconds
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    Ok(java_core::zone_offset_total_seconds(first).map(DexExecutionResult::Int))
}

fn zone_offset_of_total_seconds(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneOffset.java#ofTotalSeconds
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(total_seconds)) = invocation.arguments.first() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/ZoneOffset;:{total_seconds}")),
    ))))
}

fn zone_rules_is_fixed_offset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneRules.java#isFixedOffset
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(rules) = call.vm().zone_rules_data(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(rules.is_fixed()))))
}

fn zone_rules_get_offset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneRules.java#getOffset
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(rules) = call.vm().zone_rules_data(invocation) else {
        return Ok(None);
    };
    let Some(arg) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some((epoch_second, _nano)) = call.vm().instant_parts(arg) else {
        return Ok(None);
    };
    let total_seconds = rules.offset_seconds_at(epoch_second);
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/ZoneOffset;:{total_seconds}")),
    ))))
}

fn ldt_of_instant(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#ofInstant, ofEpochSecond
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .local_date_time_of_instant(invocation)
        .map(DexExecutionResult::Value))
}

fn ldt_at_zone(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#atZone
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .local_date_time_at_zone(invocation)
        .map(DexExecutionResult::Value))
}

fn ldt_to_local_date(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#toLocalDate
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let mut components = [0i32; 3];
    for (index, getter) in ["getYear", "getMonthValue", "getDayOfMonth"]
        .iter()
        .enumerate()
    {
        let Some(field) = java_core::local_date_time_component_field(getter) else {
            return Ok(None);
        };
        let Some(DexValue::Int(value)) = call
            .vm()
            .read_stored_instance_field(&invocation.arguments[0], &field)
        else {
            return Ok(None);
        };
        components[index] = value;
    }
    Ok(Some(DexExecutionResult::Value(
        java_core::local_date_reference(components[0], components[1], components[2]),
    )))
}

fn ldt_to_local_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#toLocalTime
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let mut parts = [0i32; 4];
    for (index, getter) in ["getHour", "getMinute", "getSecond", "getNano"]
        .iter()
        .enumerate()
    {
        let Some(field) = java_core::local_date_time_component_field(getter) else {
            return Ok(None);
        };
        let Some(DexValue::Int(value)) = call
            .vm()
            .read_stored_instance_field(&invocation.arguments[0], &field)
        else {
            return Ok(None);
        };
        parts[index] = value;
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!(
            "Ljava/time/LocalTime;:{}:{}",
            parts[0] * 3600 + parts[1] * 60 + parts[2],
            parts[3]
        )),
    ))))
}

fn ldt_to_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ChronoLocalDateTime.java#toEpochSecond
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 2 {
        return Ok(None);
    }
    let mut components = [0i32; 7];
    for (index, getter) in [
        "getYear",
        "getMonthValue",
        "getDayOfMonth",
        "getHour",
        "getMinute",
        "getSecond",
        "getNano",
    ]
    .iter()
    .enumerate()
    {
        let Some(field) = java_core::local_date_time_component_field(getter) else {
            return Ok(None);
        };
        let Some(DexValue::Int(value)) = call
            .vm()
            .read_stored_instance_field(&invocation.arguments[0], &field)
        else {
            return Ok(None);
        };
        components[index] = value;
    }
    let Some(offset_arg) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some(offset_seconds) = java_core::zone_offset_total_seconds(offset_arg) else {
        return Ok(None);
    };
    let Some(epoch_day) =
        java_core::epoch_day_from_civil_date(components[0], components[1], components[2])
    else {
        return Ok(None);
    };
    let Some(value) = epoch_day
        .checked_mul(86_400)
        .and_then(|s| {
            s.checked_add(i64::from(
                components[3] * 3600 + components[4] * 60 + components[5],
            ))
        })
        .and_then(|s| s.checked_sub(i64::from(offset_seconds)))
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(value))))
}

fn ldt_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(field) = java_core::local_date_time_component_field(&call.method().name) else {
        return Ok(None);
    };
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let Some(DexValue::Int(value)) = call
        .vm()
        .read_stored_instance_field(&invocation.arguments[0], &field)
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn zdt_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(component) = java_core::zoned_component_index(&call.method().name) else {
        return Ok(None);
    };
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(components[component])))
}

fn zdt_adjusted(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZonedDateTime.java#resolveLocal
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_adjusted(invocation, &call.method().name)
        .map(DexExecutionResult::Value))
}

fn zdt_get_day_of_week(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#getDayOfWeek
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_day_of_week(invocation)
        .map(DexExecutionResult::Value))
}

fn zdt_get_month(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    let Some(index) = usize::try_from(components[1])
        .ok()
        .and_then(|month| month.checked_sub(1))
    else {
        return Ok(None);
    };
    let Some(name) = java_core::MONTH_NAMES.get(index) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/Month;.{name}")),
    ))))
}

fn zdt_to_local_date(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZonedDateTime.java#toLocalDate
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(
        java_core::local_date_reference(components[0], components[1], components[2]),
    )))
}

fn zdt_to_local_date_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZonedDateTime.java#toLocalDateTime
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .allocate_local_date_time(components)
        .map(DexExecutionResult::Value))
}

fn zdt_to_instant(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ChronoZonedDateTime.java#toInstant
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_to_instant(invocation)
        .map(DexExecutionResult::Value))
}

fn zdt_to_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ChronoZonedDateTime.java#toEpochSecond
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_epoch_second(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn local_date_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let [DexValue::Int(year), DexValue::Int(month), DexValue::Int(day)] = invocation.arguments[..]
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(
        java_core::local_date_reference(year, month, day),
    )))
}

fn local_date_dispatch(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .vm()
        .invoke_local_date_builtin(&call.method().name, call.invocation()))
}

fn local_date_at_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#atTime
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(second) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some((year, month, day)) = java_core::local_date_parts(first) else {
        return Ok(None);
    };
    let Some((second_of_day, nano)) = java_core::local_time_parts(second) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .allocate_local_date_time([
            year,
            month,
            day,
            second_of_day / 3600,
            second_of_day / 60 % 60,
            second_of_day % 60,
            nano,
        ])
        .map(DexExecutionResult::Value))
}

fn local_date_at_start_of_day(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#atStartOfDay
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some((year, month, day)) = java_core::local_date_parts(first) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .allocate_local_date_time([year, month, day, 0, 0, 0, 0])
        .map(DexExecutionResult::Value))
}

fn local_time_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalTime.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let hour = match invocation.arguments.first() {
        Some(DexValue::Int(value)) => *value,
        _ => return Ok(None),
    };
    let minute = match invocation.arguments.get(1) {
        Some(DexValue::Int(value)) => *value,
        _ => return Ok(None),
    };
    let second = match invocation.arguments.get(2) {
        Some(DexValue::Int(value)) => *value,
        None => 0,
        _ => return Ok(None),
    };
    let nano = match invocation.arguments.get(3) {
        Some(DexValue::Int(value)) => *value,
        None => 0,
        _ => return Ok(None),
    };
    if !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
        || !(0..=999_999_999).contains(&nano)
    {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/time/DateTimeException;"),
        )));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!(
            "Ljava/time/LocalTime;:{}:{nano}",
            hour * 3600 + minute * 60 + second
        )),
    ))))
}

// cite: libcore LocalTime.java#ofNanoOfDay
fn local_time_of_nano_of_day(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Long(nano_of_day)) = invocation.arguments.first() else {
        return Ok(None);
    };
    let nanos_per_day = 86_400_000_000_000i64;
    if *nano_of_day < 0 || *nano_of_day >= nanos_per_day {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/time/DateTimeException;"),
        )));
    }
    let second_of_day = (*nano_of_day / 1_000_000_000) as i32;
    let nano = (*nano_of_day % 1_000_000_000) as i32;
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/LocalTime;:{second_of_day}:{nano}")),
    ))))
}

// cite: libcore LocalTime.java#toNanoOfDay
fn local_time_to_nano_of_day(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(first) = call.arg(0) else {
        return Ok(None);
    };
    let Some((second_of_day, nano)) = java_core::local_time_parts(first) else {
        return Ok(None);
    };
    let total = i64::from(second_of_day) * 1_000_000_000 + i64::from(nano);
    Ok(Some(DexExecutionResult::Value(DexValue::Long(total))))
}

// cite: libcore LocalTime.java#format
fn local_time_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([time_val, formatter_val]) = call.args() else {
        return Ok(None);
    };
    if matches!(formatter_val, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let Some(pattern) = date_time_formatter_pattern(formatter_val) else {
        return Ok(None);
    };
    match format_temporal_with_pattern(time_val, pattern) {
        PatternFormatResult::Ok(formatted) => Ok(Some(DexExecutionResult::Value(
            DexValue::String(std::rc::Rc::from(formatted)),
        ))),
        PatternFormatResult::UnsupportedField => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/time/temporal/UnsupportedTemporalTypeException;"),
        ))),
        PatternFormatResult::UnsupportedTemporal => Ok(None),
    }
}

fn duration_zero(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(duration_reference(0, 0))
}

fn duration_reference(seconds: i64, nanos: i32) -> DexValue {
    DexValue::Reference(std::rc::Rc::from(format!(
        "Ljava/time/Duration;:{seconds}:{nanos}"
    )))
}

fn duration_parts(value: &DexValue) -> Option<(i64, i32)> {
    let DexValue::Reference(reference) = value else {
        return None;
    };
    let payload = reference.strip_prefix("Ljava/time/Duration;:")?;
    let (seconds, nanos) = payload.split_once(':')?;
    Some((seconds.parse().ok()?, nanos.parse().ok()?))
}

fn normalize_duration(seconds: i64, nano_adjustment: i64) -> Option<(i64, i32)> {
    let nanos_per_sec = 1_000_000_000i64;
    let secs = seconds.checked_add(nano_adjustment.div_euclid(nanos_per_sec))?;
    let nanos = nano_adjustment.rem_euclid(nanos_per_sec) as i32;
    Some((secs, nanos))
}

// cite: libcore Duration.java#ofMillis
fn duration_of_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Long(millis)) = call.arg(0) else {
        return Ok(None);
    };
    let secs = millis.div_euclid(1000);
    let nanos = (millis.rem_euclid(1000) * 1_000_000) as i32;
    Ok(Some(DexExecutionResult::Value(duration_reference(
        secs, nanos,
    ))))
}

// cite: libcore Duration.java#ofSeconds
fn duration_of_seconds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Long(seconds)) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(duration_reference(
        *seconds, 0,
    ))))
}

// cite: libcore Duration.java#ofSeconds
fn duration_of_seconds_nano(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (seconds, nano_adj) = match args {
        [DexValue::Long(s), DexValue::Long(n)] => (*s, *n),
        [DexValue::Long(s), DexValue::Long(_), DexValue::Long(n), DexValue::Long(_)] => (*s, *n),
        _ => return Ok(None),
    };
    let Some((secs, nanos)) = normalize_duration(seconds, nano_adj) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ArithmeticException;"),
        )));
    };
    Ok(Some(DexExecutionResult::Value(duration_reference(
        secs, nanos,
    ))))
}

// cite: libcore Duration.java#ofNanos
fn duration_of_nanos(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(DexValue::Long(nanos)) = call.arg(0) else {
        return Ok(None);
    };
    let Some((secs, rem_nanos)) = normalize_duration(0, *nanos) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ArithmeticException;"),
        )));
    };
    Ok(Some(DexExecutionResult::Value(duration_reference(
        secs, rem_nanos,
    ))))
}

// cite: libcore Duration.java#toNanos
fn duration_to_nanos(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some((secs, nanos)) = call.arg(0).and_then(duration_parts) else {
        return Ok(None);
    };
    let mut temp_seconds = secs;
    let mut temp_nanos = i64::from(nanos);
    if temp_seconds < 0 {
        temp_seconds += 1;
        temp_nanos -= 1_000_000_000;
    }
    let Some(total) = temp_seconds
        .checked_mul(1_000_000_000)
        .and_then(|v| v.checked_add(temp_nanos))
    else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ArithmeticException;"),
        )));
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(total))))
}

// cite: libcore Duration.java#toMillis
fn duration_to_millis(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some((secs, nanos)) = call.arg(0).and_then(duration_parts) else {
        return Ok(None);
    };
    let mut temp_seconds = secs;
    let mut temp_nanos = i64::from(nanos);
    if temp_seconds < 0 {
        temp_seconds += 1;
        temp_nanos -= 1_000_000_000;
    }
    let Some(total) = temp_seconds
        .checked_mul(1000)
        .and_then(|v| v.checked_add(temp_nanos / 1_000_000))
    else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ArithmeticException;"),
        )));
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(total))))
}

// cite: libcore Duration.java#getSeconds
fn duration_get_seconds(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some((secs, _)) = call.arg(0).and_then(duration_parts) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(secs))))
}

// cite: libcore Duration.java#getNano
fn duration_get_nano(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some((_, nanos)) = call.arg(0).and_then(duration_parts) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(nanos)))
}

// cite: libcore Duration.java#isZero
fn duration_is_zero(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some((secs, nanos)) = call.arg(0).and_then(duration_parts) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(
        secs == 0 && nanos == 0,
    ))))
}

// cite: libcore Duration.java#isNegative
fn duration_is_negative(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some((secs, _)) = call.arg(0).and_then(duration_parts) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(secs < 0))))
}

// cite: libcore Duration.java#compareTo
fn duration_compare_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([left, right]) = call.args() else {
        return Ok(None);
    };
    if matches!(right, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let Some(l) = duration_parts(left) else {
        return Ok(None);
    };
    let Some(r) = duration_parts(right) else {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/ClassCastException;"),
        )));
    };
    let cmp = match l.cmp(&r) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    };
    Ok(Some(DexExecutionResult::Int(cmp)))
}

// cite: libcore Duration.java#equals
fn duration_equals(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([left, right]) = call.args() else {
        return Ok(None);
    };
    let eq = match (duration_parts(left), duration_parts(right)) {
        (Some(l), Some(r)) => l == r,
        _ => false,
    };
    Ok(Some(DexExecutionResult::Int(i32::from(eq))))
}

fn date_time_formatter_pattern(value: &DexValue) -> Option<&str> {
    let DexValue::Reference(reference) = value else {
        return None;
    };
    reference.strip_prefix("Ljava/time/format/DateTimeFormatter;:")
}

fn is_valid_date_time_pattern_letter(ch: char) -> bool {
    matches!(
        ch,
        'G' | 'u'
            | 'y'
            | 'D'
            | 'M'
            | 'L'
            | 'd'
            | 'Q'
            | 'q'
            | 'Y'
            | 'w'
            | 'W'
            | 'E'
            | 'e'
            | 'c'
            | 'F'
            | 'a'
            | 'h'
            | 'K'
            | 'k'
            | 'H'
            | 'm'
            | 's'
            | 'S'
            | 'A'
            | 'n'
            | 'N'
            | 'V'
            | 'z'
            | 'O'
            | 'X'
            | 'x'
            | 'Z'
            | 'p'
    )
}

fn validate_date_time_pattern(pattern: &str) -> bool {
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\'' {
            i += 1;
            if i < chars.len() && chars[i] == '\'' {
                i += 1;
                continue;
            }
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if i + 1 < chars.len() && chars[i + 1] == '\'' {
                        i += 2;
                    } else {
                        i += 1;
                        closed = true;
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            if !closed {
                return false;
            }
        } else if ch.is_ascii_alphabetic() {
            if !is_valid_date_time_pattern_letter(ch) {
                return false;
            }
            while i < chars.len() && chars[i] == ch {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    true
}

// cite: libcore DateTimeFormatter.java#ofPattern
fn date_time_formatter_of_pattern(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(arg) = call.arg(0) else {
        return Ok(None);
    };
    let pattern = match arg {
        DexValue::Null => {
            return Ok(Some(DexExecutionResult::Throw(
                call.alloc_object("Ljava/lang/NullPointerException;"),
            )));
        }
        DexValue::String(s) => s.clone(),
        _ => return Ok(None),
    };
    if !validate_date_time_pattern(&pattern) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/IllegalArgumentException;"),
        )));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/format/DateTimeFormatter;:{pattern}")),
    ))))
}

// cite: libcore DateTimeFormatter.java#withLocale
fn date_time_formatter_with_locale(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, locale]) = call.args() else {
        return Ok(None);
    };
    if matches!(locale, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let receiver = receiver.clone();
    if date_time_formatter_pattern(&receiver).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(receiver)))
}

// cite: libcore DateTimeFormatter.java#format
fn date_time_formatter_format(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([formatter_val, temporal_val]) = call.args() else {
        return Ok(None);
    };
    if matches!(temporal_val, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/lang/NullPointerException;"),
        )));
    }
    let Some(pattern) = date_time_formatter_pattern(formatter_val) else {
        return Ok(None);
    };
    match format_temporal_with_pattern(temporal_val, pattern) {
        PatternFormatResult::Ok(formatted) => Ok(Some(DexExecutionResult::Value(
            DexValue::String(std::rc::Rc::from(formatted)),
        ))),
        PatternFormatResult::UnsupportedField => Ok(Some(DexExecutionResult::Throw(
            call.alloc_object("Ljava/time/temporal/UnsupportedTemporalTypeException;"),
        ))),
        PatternFormatResult::UnsupportedTemporal => Ok(None),
    }
}

enum PatternFormatResult {
    Ok(String),
    UnsupportedField,
    UnsupportedTemporal,
}

// cite: libcore DateTimeFormatterBuilder.java#appendPattern
fn format_temporal_with_pattern(temporal: &DexValue, pattern: &str) -> PatternFormatResult {
    let Some((second_of_day, nano)) = java_core::local_time_parts(temporal) else {
        return PatternFormatResult::UnsupportedTemporal;
    };
    let hour24 = second_of_day / 3600;
    let minute = (second_of_day / 60) % 60;
    let second = second_of_day % 60;
    let hour12 = match hour24 % 12 {
        0 => 12,
        h => h,
    };

    let mut out = String::new();
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\'' {
            i += 1;
            if i < chars.len() && chars[i] == '\'' {
                out.push('\'');
                i += 1;
                continue;
            }
            while i < chars.len() {
                if chars[i] == '\'' {
                    if i + 1 < chars.len() && chars[i + 1] == '\'' {
                        out.push('\'');
                        i += 2;
                    } else {
                        i += 1;
                        break;
                    }
                } else {
                    out.push(chars[i]);
                    i += 1;
                }
            }
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i] == ch {
                i += 1;
            }
            let count = i - start;
            match ch {
                'H' => out.push_str(&format!("{hour24:0width$}", width = count)),
                'h' => out.push_str(&format!("{hour12:0width$}", width = count)),
                'K' => out.push_str(&format!("{:0width$}", hour24 % 12, width = count)),
                'k' => out.push_str(&format!(
                    "{:0width$}",
                    if hour24 == 0 { 24 } else { hour24 },
                    width = count
                )),
                'm' => out.push_str(&format!("{minute:0width$}", width = count)),
                's' => out.push_str(&format!("{second:0width$}", width = count)),
                'S' => {
                    let nanos_str = format!("{nano:09}");
                    let take = count.min(9);
                    out.push_str(&nanos_str[..take]);
                }
                'a' => out.push_str(if hour24 < 12 { "AM" } else { "PM" }),
                _ => return PatternFormatResult::UnsupportedField,
            }
        } else {
            out.push(ch);
            i += 1;
        }
    }
    PatternFormatResult::Ok(out)
}

fn local_time_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalTime.java#getHour, getMinute, getSecond, toSecondOfDay
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some((second_of_day, nano)) = java_core::local_time_parts(first) else {
        return Ok(None);
    };
    let value = match call.method().name.as_str() {
        "getHour" => second_of_day / 3600,
        "getMinute" => second_of_day / 60 % 60,
        "getSecond" => second_of_day % 60,
        "getNano" => nano,
        "toSecondOfDay" => second_of_day,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn week_fields_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore WeekFields.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::week_fields_of_locale(invocation).map(DexExecutionResult::Value))
}

fn week_fields_first_day(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore WeekFields.java#getFirstDayOfWeek
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some((first_day, _min_days)) = java_core::week_fields_parts(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/DayOfWeek;.{first_day}")),
    ))))
}

fn week_fields_min_days(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore WeekFields.java#getMinimalDaysInFirstWeek
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some((_first_day, min_days)) = java_core::week_fields_parts(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(min_days)))
}

fn day_of_week_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore DayOfWeek.java#ENUMS
    let values = java_core::DAY_OF_WEEK_NAMES
        .iter()
        .map(|name| DexValue::Reference(std::rc::Rc::from(format!("Ljava/time/DayOfWeek;.{name}"))))
        .collect();
    Ok(Some(DexExecutionResult::Value(
        call.vm()
            .allocate_filled_array("[Ljava/time/DayOfWeek;".to_owned(), values),
    )))
}

fn day_of_week_get_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore DayOfWeek.java#getValue
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::day_of_week_value(invocation).map(DexExecutionResult::Int))
}

fn day_of_week_get_display_name(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    // cite: libcore DayOfWeek.java#getDisplayName
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::day_of_week_display_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn month_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#ENUMS
    let values = java_core::MONTH_NAMES
        .iter()
        .map(|name| DexValue::Reference(std::rc::Rc::from(format!("Ljava/time/Month;.{name}"))))
        .collect();
    Ok(Some(DexExecutionResult::Value(
        call.vm()
            .allocate_filled_array("[Ljava/time/Month;".to_owned(), values),
    )))
}

fn month_get_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#getValue
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::month_value(invocation).map(DexExecutionResult::Int))
}

fn month_get_display_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#getDisplayName
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::month_display_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}
